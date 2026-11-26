use loco_rs::prelude::*;
use sea_orm::TransactionTrait;

use super::{Column, Entity, Model, Status};
use crate::models::{_entities::ar_payment_allocations, ledger::Attempt};

impl Model {
    /// Deletes a payment accounting refused (nothing of it is booked), unless
    /// another request took it over meanwhile.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub(super) async fn abort(
        db: &DatabaseConnection,
        id: Uuid,
        attempt: Attempt,
    ) -> ModelResult<()> {
        let txn = db.begin().await?;
        let held = Entity::find()
            .filter(Column::Id.eq(id))
            .filter(Column::Status.eq(Status::Posting.as_str()))
            .filter(Column::PendingAttempt.eq(attempt.token))
            .lock_exclusive()
            .one(&txn)
            .await?;
        if held.is_some() {
            ar_payment_allocations::Entity::delete_many()
                .filter(ar_payment_allocations::Column::ArPaymentId.eq(id))
                .exec(&txn)
                .await?;
            Entity::delete_by_id(id).exec(&txn).await?;
        }
        txn.commit().await?;
        Ok(())
    }
}
