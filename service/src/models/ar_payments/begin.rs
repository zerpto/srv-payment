use loco_rs::prelude::*;
use sea_orm::{ActiveValue, TransactionTrait};

use super::{ActiveModel, CheckedPayment, Model, Status};
use crate::models::{
    _entities::ar_payment_allocations,
    ledger::{Attempt, LedgerCall},
};

impl Model {
    /// Writes a checked payment in `posting`, with its allocations and the
    /// journal call that books it, held by the returned attempt. Nothing is
    /// booked yet.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn begin(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        checked: CheckedPayment,
    ) -> ModelResult<(Self, Attempt)> {
        let id = Uuid::now_v7();
        let mut plan = checked.plan;
        for call in &mut plan.calls {
            if let LedgerCall::Post(post) = call {
                post.source_id = id;
            }
        }
        let attempt = Attempt::new();
        let new = checked.new;
        let txn = db.begin().await?;
        let payment = ActiveModel {
            id: ActiveValue::set(id),
            tenant_id: ActiveValue::set(tenant_id),
            customer_id: ActiveValue::set(new.customer_id),
            cash_account_id: ActiveValue::set(new.cash_account_id),
            payment_date: ActiveValue::set(new.payment_date),
            currency: ActiveValue::set(new.currency),
            amount: ActiveValue::set(new.amount),
            method: ActiveValue::set(new.method),
            reference: ActiveValue::set(new.reference),
            status: ActiveValue::set(Status::Posting.as_str().to_string()),
            journal_entry_id: ActiveValue::set(None),
            pending_request: ActiveValue::set(Some(plan.to_json()?)),
            pending_attempt: ActiveValue::set(Some(attempt.token)),
            pending_claimed_until: ActiveValue::set(Some(Attempt::expiry())),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        for share in &checked.shares {
            ar_payment_allocations::ActiveModel {
                ar_payment_id: ActiveValue::set(payment.id),
                ar_invoice_id: ActiveValue::set(share.invoice_id),
                amount: ActiveValue::set(share.amount),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
        }
        txn.commit().await?;
        Ok((payment, attempt))
    }
}
