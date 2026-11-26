use loco_rs::app::AppContext;
use sea_orm::prelude::Decimal;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::accounting::v1::ControlAccountRole;

use super::{CheckedPayment, NewPayment, PaymentError};
use crate::{
    grpc::peers,
    models::{
        ledger::{
            AccountRole, JournalLine, LedgerCall, Operation, Pending, PostCall, Role, Source,
        },
        merge_shares,
    },
};

impl NewPayment {
    /// Asks the peers whether the payment can be recorded: the tenant's
    /// currency (IAM), the customer (partner), the cash account, the period
    /// and the control accounts (accounting) and the invoices (invoicing).
    /// Call it with no transaction open.
    ///
    /// # Errors
    ///
    /// `503` when a peer cannot answer. `Ok(Err(..))` says why the payment is
    /// refused.
    pub async fn check(
        self,
        ctx: &AppContext,
        tenant_id: Uuid,
    ) -> Result<Result<CheckedPayment, PaymentError>, Problem> {
        let shares = merge_shares(&self.allocations);
        let allocated: Decimal = shares.iter().map(|share| share.amount).sum();
        if allocated > self.amount {
            return Ok(Err(PaymentError::AllocationsExceedAmount));
        }
        let tenant = peers::tenant(ctx, tenant_id).await?;
        if self.currency != tenant.base_currency {
            return Ok(Err(PaymentError::CurrencyMismatch));
        }
        if !peers::customer_active(ctx, tenant_id, self.customer_id).await? {
            return Ok(Err(PaymentError::UnknownCustomer));
        }
        let Some(cash) = peers::cash_account(ctx, tenant_id, self.cash_account_id)
            .await?
            .filter(|cash| cash.usable)
        else {
            return Ok(Err(PaymentError::UnknownCashAccount));
        };
        let ids: Vec<Uuid> = shares.iter().map(|share| share.invoice_id).collect();
        let invoices = peers::customer_invoices(ctx, tenant_id, &ids).await?;
        for share in &shares {
            let Some(invoice) = invoices
                .get(&share.invoice_id)
                .filter(|invoice| invoice.party_id == self.customer_id)
            else {
                return Ok(Err(PaymentError::UnknownInvoice));
            };
            if !invoice.payable {
                return Ok(Err(PaymentError::InvoiceNotPayable));
            }
            if invoice.currency != self.currency {
                return Ok(Err(PaymentError::CurrencyMismatch));
            }
            if share.amount > invoice.amount_due {
                return Ok(Err(PaymentError::ExceedsAmountDue));
            }
        }
        if peers::period_closed(ctx, tenant_id, self.payment_date).await? {
            return Ok(Err(PaymentError::PeriodClosed));
        }
        let held = self.amount - allocated;
        let mut roles = Vec::new();
        if allocated > Decimal::ZERO {
            roles.push(ControlAccountRole::AccountsReceivable);
        }
        if held > Decimal::ZERO {
            roles.push(ControlAccountRole::UnearnedRevenue);
        }
        let control = if roles.is_empty() {
            peers::ControlAccounts::default()
        } else {
            peers::control_accounts(ctx, tenant_id, &roles).await?
        };

        // The money comes into the bank; invoices are settled for what was
        // applied, and the rest is held for the customer.
        let mut lines = vec![JournalLine::debit(cash.gl_account_id, self.amount)];
        let mut accounts = vec![AccountRole {
            account_id: cash.gl_account_id,
            role: Role::Cash,
        }];
        if allocated > Decimal::ZERO {
            let Some(receivable) = control.get(ControlAccountRole::AccountsReceivable) else {
                return Ok(Err(PaymentError::ReceivableAccountMissing));
            };
            lines.push(JournalLine::credit(receivable, allocated));
            accounts.push(AccountRole {
                account_id: receivable,
                role: Role::Receivable,
            });
        }
        if held > Decimal::ZERO {
            let Some(unearned) = control.get(ControlAccountRole::UnearnedRevenue) else {
                return Ok(Err(PaymentError::UnearnedAccountMissing));
            };
            lines.push(JournalLine::credit(unearned, held));
            accounts.push(AccountRole {
                account_id: unearned,
                role: Role::Unearned,
            });
        }
        let plan = Pending {
            operation: Operation::Record,
            date: self.payment_date,
            allocation_ids: Vec::new(),
            calls: vec![LedgerCall::Post(PostCall {
                source: Source::ArPayment,
                // Set by `begin` once the payment has its id.
                source_id: Uuid::nil(),
                date: self.payment_date,
                description: "Payment from customer".to_string(),
                currency: self.currency.clone(),
                lines,
            })],
            accounts,
        };
        Ok(Ok(CheckedPayment {
            new: self,
            shares,
            plan,
        }))
    }
}
