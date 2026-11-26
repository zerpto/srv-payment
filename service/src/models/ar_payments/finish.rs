use loco_rs::prelude::*;
use sea_orm::{ActiveValue, TransactionTrait};
use zerpto_core::events::outbox;

use super::{Column, Entity, Model, PaymentError, Status};
use crate::models::{_entities::ar_payment_allocations, ledger::Attempt};

impl Model {
    /// Marks the payment `posted` with its journal entry and puts
    /// `customer_payment.posted` in the outbox, in one transaction.
    ///
    /// # Errors
    ///
    /// When a query fails. `Ok(Err(Busy))` when another request took the
    /// payment over meanwhile.
    pub(super) async fn finish(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        id: Uuid,
        attempt: Attempt,
        journal_entry_id: Uuid,
    ) -> ModelResult<Result<Self, PaymentError>> {
        let txn = db.begin().await?;
        let payment = Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.eq(id))
            .lock_exclusive()
            .one(&txn)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        if payment.status == Status::Posted.as_str() {
            return Ok(Ok(payment));
        }
        if payment.pending_attempt != Some(attempt.token) {
            return Ok(Err(PaymentError::Busy));
        }
        let mut row = payment.into_active_model();
        row.status = ActiveValue::set(Status::Posted.as_str().to_string());
        row.journal_entry_id = ActiveValue::set(Some(journal_entry_id));
        row.pending_request = ActiveValue::set(None);
        row.pending_attempt = ActiveValue::set(None);
        row.pending_claimed_until = ActiveValue::set(None);
        let payment = row.update(&txn).await?;
        let allocations = ar_payment_allocations::Entity::find()
            .filter(ar_payment_allocations::Column::ArPaymentId.eq(payment.id))
            .order_by_asc(ar_payment_allocations::Column::Id)
            .all(&txn)
            .await?;
        let (subject, event) = payment.posted_event(&allocations);
        outbox::Model::enqueue(&txn, &subject, &event).await?;
        txn.commit().await?;
        Ok(Ok(payment))
    }
}
