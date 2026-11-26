use loco_rs::{app::AppContext, prelude::*};
use sea_orm::{prelude::Decimal, ActiveValue, TransactionTrait};
use zerpto_core::http::problem::Problem;
use zerpto_proto::accounting::v1::ControlAccountRole;

use super::{Model, PaymentError, Settled, Status};
use crate::{
    grpc::peers,
    models::{
        ap_payment_allocations::{self, AllocationStatus, Cause},
        ledger::{
            AccountRole, JournalLine, LedgerCall, Operation, Pending, PostCall, Role, Source,
        },
        merge_shares, NewAllocation,
    },
};

impl Model {
    /// Applies more of a posted payment to bills of its vendor, on the
    /// tenant's today: one new allocation per bill (never merged with an
    /// earlier one), each booked by its own `AP_PAYMENT_ALLOCATION` entry (Dr
    /// Accounts Payable, Cr Vendor Advances). Publishes
    /// `vendor_payment.allocated` with cause `manual`.
    ///
    /// # Errors
    ///
    /// `503` when a peer cannot answer (a retry finishes what was started).
    /// `Ok(Err(..))` says why it was refused; nothing is left booked then.
    pub async fn allocate(
        ctx: &AppContext,
        tenant_id: Uuid,
        id: Uuid,
        allocations: &[NewAllocation],
    ) -> Result<Result<Self, PaymentError>, Problem> {
        match Self::resume(ctx, tenant_id, id).await? {
            Settled::Busy => return Ok(Err(PaymentError::Busy)),
            // The same request again after a lost answer: what it started is
            // done now.
            Settled::Finished {
                operation: Operation::Allocate,
                result,
            } => {
                return match result {
                    Ok(()) => Ok(Self::find_for_tenant(&ctx.db, tenant_id, id)
                        .await?
                        .ok_or(PaymentError::NotPosted)),
                    Err(err) => Ok(Err(err)),
                };
            }
            Settled::Nothing | Settled::Finished { .. } => {}
        }
        let Some(payment) = Self::find_for_tenant(&ctx.db, tenant_id, id).await? else {
            return Err(Problem::not_found("No such payment."));
        };
        if payment.status != Status::Posted.as_str() {
            return Ok(Err(PaymentError::NotPosted));
        }
        let shares = merge_shares(allocations);
        let ids: Vec<Uuid> = shares.iter().map(|share| share.invoice_id).collect();
        let bills = peers::vendor_bills(ctx, tenant_id, &ids).await?;
        for share in &shares {
            let Some(bill) = bills.get(&share.invoice_id) else {
                return Ok(Err(PaymentError::UnknownInvoice));
            };
            if bill.party_id != payment.vendor_id {
                return Ok(Err(PaymentError::VendorMismatch));
            }
            if !bill.payable {
                return Ok(Err(PaymentError::InvoiceNotPosted));
            }
            if share.amount > bill.amount_due {
                return Ok(Err(PaymentError::ExceedsAmountDue));
            }
        }
        let today = peers::tenant(ctx, tenant_id).await?.today();
        if peers::period_closed(ctx, tenant_id, today).await? {
            return Ok(Err(PaymentError::PeriodClosed));
        }
        let control = peers::control_accounts(
            ctx,
            tenant_id,
            &[
                ControlAccountRole::AccountsPayable,
                ControlAccountRole::VendorAdvances,
            ],
        )
        .await?;
        let Some(payable) = control.get(ControlAccountRole::AccountsPayable) else {
            return Ok(Err(PaymentError::PayableAccountMissing));
        };
        let Some(advance) = control.get(ControlAccountRole::VendorAdvances) else {
            return Ok(Err(PaymentError::AdvanceAccountMissing));
        };

        let txn = ctx.db.begin().await?;
        let current = Self::lock(&txn, tenant_id, id).await?;
        if current.status != Status::Posted.as_str() {
            return Ok(Err(PaymentError::NotPosted));
        }
        if current.pending_request.is_some() {
            return Ok(Err(PaymentError::Busy));
        }
        let wanted: Decimal = shares.iter().map(|share| share.amount).sum();
        if wanted > current.unallocated(&txn).await? {
            return Ok(Err(PaymentError::ExceedsUnallocated));
        }
        let mut allocation_ids = Vec::with_capacity(shares.len());
        let mut calls = Vec::with_capacity(shares.len());
        for share in &shares {
            let row = ap_payment_allocations::ActiveModel {
                ap_payment_id: ActiveValue::set(id),
                ap_invoice_id: ActiveValue::set(share.invoice_id),
                amount: ActiveValue::set(share.amount),
                allocated_on: ActiveValue::set(today),
                status: ActiveValue::set(AllocationStatus::Pending.as_str().to_string()),
                cause: ActiveValue::set(Cause::Manual.as_str().to_string()),
                journal_entry_id: ActiveValue::set(None),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
            allocation_ids.push(row.id);
            calls.push(LedgerCall::Post(PostCall {
                source: Source::ApPaymentAllocation,
                source_id: row.id,
                date: today,
                description: "Payment applied to bill".to_string(),
                currency: current.currency.clone(),
                lines: vec![
                    JournalLine::debit(payable, share.amount),
                    JournalLine::credit(advance, share.amount),
                ],
            }));
        }
        let plan = Pending {
            operation: Operation::Allocate,
            date: today,
            allocation_ids,
            calls,
            accounts: vec![
                AccountRole {
                    account_id: payable,
                    role: Role::Payable,
                },
                AccountRole {
                    account_id: advance,
                    role: Role::Advance,
                },
            ],
        };
        let (held, attempt) = current.hold(&txn, &plan).await?;
        txn.commit().await?;
        Self::settle(ctx, tenant_id, held, attempt).await
    }
}
