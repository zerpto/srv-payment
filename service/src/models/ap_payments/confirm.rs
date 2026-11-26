use loco_rs::app::AppContext;
use sea_orm::{prelude::Decimal, ActiveValue, TransactionTrait};
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::accounting::v1::ControlAccountRole;

use super::{Funding, Model, PaymentError, Settled, Status};
use crate::{
    grpc::peers,
    models::{
        ap_payment_allocations::{self, AllocationStatus},
        ledger::{
            AccountRole, JournalLine, LedgerCall, Operation, Pending, PostCall, Role, Source,
        },
    },
};
use loco_rs::prelude::*;

impl Model {
    /// Posts a draft: books one `AP_PAYMENT_ALLOCATION` entry per allocation
    /// (Dr Accounts Payable, Cr Vendor Advances) and then the payment's own
    /// `AP_PAYMENT` entry (Dr Vendor Advances, Cr the cash account or the
    /// card's liability), then marks it `posted` and publishes
    /// `vendor_payment.posted`. Confirming a posted payment again answers it
    /// as it is.
    ///
    /// # Errors
    ///
    /// `503` when a peer cannot answer (a retry finishes what was started).
    /// `Ok(Err(..))` says why it was refused; nothing is left booked then.
    pub async fn confirm(
        ctx: &AppContext,
        tenant_id: Uuid,
        id: Uuid,
    ) -> Result<Result<Self, PaymentError>, Problem> {
        match Self::resume(ctx, tenant_id, id).await? {
            Settled::Busy => return Ok(Err(PaymentError::Busy)),
            Settled::Finished {
                operation: Operation::Confirm,
                result,
            } => {
                if let Err(err) = result {
                    return Ok(Err(err));
                }
            }
            Settled::Nothing | Settled::Finished { .. } => {}
        }
        let Some(payment) = Self::find_for_tenant(&ctx.db, tenant_id, id).await? else {
            return Err(Problem::not_found("No such payment."));
        };
        if payment.status == Status::Posted.as_str() && payment.journal_entry_id.is_some() {
            return Ok(Ok(payment));
        }
        if payment.status != Status::Draft.as_str() {
            return Ok(Err(PaymentError::NotDraft));
        }
        let plan = match Self::plan_confirm(ctx, &payment).await? {
            Ok(plan) => plan,
            Err(err) => return Ok(Err(err)),
        };

        let txn = ctx.db.begin().await?;
        let current = Self::lock(&txn, tenant_id, id).await?;
        if current.status != Status::Draft.as_str() {
            return Ok(Err(PaymentError::NotDraft));
        }
        if current.pending_request.is_some() || current.updated_at != payment.updated_at {
            return Ok(Err(PaymentError::Busy));
        }
        for allocation_id in &plan.allocation_ids {
            ap_payment_allocations::ActiveModel {
                id: ActiveValue::unchanged(*allocation_id),
                status: ActiveValue::set(AllocationStatus::Pending.as_str().to_string()),
                updated_at: ActiveValue::set(chrono::Utc::now().into()),
                ..Default::default()
            }
            .update(&txn)
            .await?;
        }
        let (held, attempt) = current.hold(&txn, &plan).await?;
        txn.commit().await?;
        Self::settle(ctx, tenant_id, held, attempt).await
    }

    /// Checks a draft against its peers and plans its entries: the tenant's
    /// currency (IAM), `paid_via`, the period and the control accounts
    /// (accounting) and the bills (invoicing).
    async fn plan_confirm(
        ctx: &AppContext,
        payment: &Self,
    ) -> Result<Result<Pending, PaymentError>, Problem> {
        let tenant_id = payment.tenant_id;
        let rows = ap_payment_allocations::Entity::find()
            .filter(ap_payment_allocations::Column::ApPaymentId.eq(payment.id))
            .order_by_asc(ap_payment_allocations::Column::Id)
            .all(&ctx.db)
            .await?;
        let allocated: Decimal = rows.iter().map(|row| row.amount).sum();
        if allocated > payment.amount {
            return Ok(Err(PaymentError::AllocationsExceedAmount));
        }
        let tenant = peers::tenant(ctx, tenant_id).await?;
        if payment.currency != tenant.base_currency {
            return Ok(Err(PaymentError::CurrencyMismatch));
        }
        let (funding_account, funding_role) = match payment.funding() {
            Funding::CashAccount(cash_id) => {
                let Some(cash) = peers::cash_account(ctx, tenant_id, cash_id)
                    .await?
                    .filter(|cash| cash.usable)
                else {
                    return Ok(Err(PaymentError::UnknownCashAccount));
                };
                (cash.gl_account_id, Role::Cash)
            }
            Funding::CreditCard(card_id) => {
                let Some(card) = peers::credit_card(ctx, tenant_id, card_id)
                    .await?
                    .filter(|card| card.accepts_postings)
                else {
                    return Ok(Err(PaymentError::UnknownCreditCard));
                };
                if !card.active {
                    return Ok(Err(PaymentError::CreditCardArchived));
                }
                if !card.fits(payment.amount) {
                    return Ok(Err(PaymentError::CreditLimitExceeded));
                }
                (card.gl_account_id, Role::Card)
            }
        };
        let ids: Vec<Uuid> = rows.iter().map(|row| row.ap_invoice_id).collect();
        let bills = peers::vendor_bills(ctx, tenant_id, &ids).await?;
        for row in &rows {
            let Some(bill) = bills.get(&row.ap_invoice_id) else {
                return Ok(Err(PaymentError::UnknownInvoice));
            };
            if bill.party_id != payment.vendor_id {
                return Ok(Err(PaymentError::VendorMismatch));
            }
            if !bill.payable {
                return Ok(Err(PaymentError::InvoiceNotPosted));
            }
            if bill.currency != payment.currency {
                return Ok(Err(PaymentError::CurrencyMismatch));
            }
            if row.amount > bill.amount_due {
                return Ok(Err(PaymentError::ExceedsAmountDue));
            }
        }
        if peers::period_closed(ctx, tenant_id, payment.payment_date).await? {
            return Ok(Err(PaymentError::PeriodClosed));
        }
        let mut roles = vec![ControlAccountRole::VendorAdvances];
        if !rows.is_empty() {
            roles.push(ControlAccountRole::AccountsPayable);
        }
        let control = peers::control_accounts(ctx, tenant_id, &roles).await?;
        let Some(advance) = control.get(ControlAccountRole::VendorAdvances) else {
            return Ok(Err(PaymentError::AdvanceAccountMissing));
        };
        let payable = if rows.is_empty() {
            None
        } else {
            let Some(payable) = control.get(ControlAccountRole::AccountsPayable) else {
                return Ok(Err(PaymentError::PayableAccountMissing));
            };
            Some(payable)
        };

        let mut accounts = vec![
            AccountRole {
                account_id: funding_account,
                role: funding_role,
            },
            AccountRole {
                account_id: advance,
                role: Role::Advance,
            },
        ];
        let mut calls = Vec::with_capacity(rows.len() + 1);
        if let Some(payable) = payable {
            accounts.push(AccountRole {
                account_id: payable,
                role: Role::Payable,
            });
            // Each allocation first: settled out of the advance the payment's
            // own entry puts there. A refusal of any of these can be undone
            // while the payment's own entry is not booked yet.
            for row in &rows {
                calls.push(LedgerCall::Post(PostCall {
                    source: Source::ApPaymentAllocation,
                    source_id: row.id,
                    date: payment.payment_date,
                    description: "Payment applied to bill".to_string(),
                    currency: payment.currency.clone(),
                    lines: vec![
                        JournalLine::debit(payable, row.amount),
                        JournalLine::credit(advance, row.amount),
                    ],
                }));
            }
        }
        calls.push(LedgerCall::Post(PostCall {
            source: Source::ApPayment,
            source_id: payment.id,
            date: payment.payment_date,
            description: "Payment to vendor".to_string(),
            currency: payment.currency.clone(),
            lines: vec![
                JournalLine::debit(advance, payment.amount),
                JournalLine::credit(funding_account, payment.amount),
            ],
        }));
        Ok(Ok(Pending {
            operation: Operation::Confirm,
            date: payment.payment_date,
            allocation_ids: rows.iter().map(|row| row.id).collect(),
            calls,
            accounts,
        }))
    }
}
