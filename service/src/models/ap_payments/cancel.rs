use loco_rs::prelude::*;
use sea_orm::{ActiveValue, TransactionTrait};

use super::{Model, PaymentError, Status};

impl Model {
    /// Drops a draft: nothing was booked and no bill was touched. Cancelling
    /// a cancelled payment again answers it as it is.
    ///
    /// # Errors
    ///
    /// When a query fails. `Ok(Err(NotCancellable))` for a payment that is
    /// not a draft, or is being confirmed.
    pub async fn cancel(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        id: Uuid,
    ) -> ModelResult<Result<Self, PaymentError>> {
        let txn = db.begin().await?;
        let payment = Self::lock(&txn, tenant_id, id).await?;
        if payment.status == Status::Cancelled.as_str() {
            return Ok(Ok(payment));
        }
        if payment.status != Status::Draft.as_str() || payment.pending_request.is_some() {
            return Ok(Err(PaymentError::NotCancellable));
        }
        let mut row = payment.into_active_model();
        row.status = ActiveValue::set(Status::Cancelled.as_str().to_string());
        let payment = row.update(&txn).await?;
        txn.commit().await?;
        Ok(Ok(payment))
    }
}
