use chrono::{DateTime, FixedOffset};
use loco_rs::prelude::*;
use sea_orm::{ActiveValue, TransactionTrait};

use super::{create::store_drafts, CheckedDraft, Model, PaymentError, Status};
use crate::models::ap_payment_allocations;

impl Model {
    /// Writes a changed draft checked by its peers. `seen` is the
    /// `updated_at` the changes were merged into: a draft changed since is
    /// refused (`Busy`), so a change never undoes another one it did not see.
    ///
    /// # Errors
    ///
    /// When a query fails. `Ok(Err(..))` when the payment is no longer a
    /// draft that can be changed.
    pub async fn apply_changes(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        id: Uuid,
        seen: DateTime<FixedOffset>,
        checked: CheckedDraft,
    ) -> ModelResult<Result<Self, PaymentError>> {
        let txn = db.begin().await?;
        let current = Self::lock(&txn, tenant_id, id).await?;
        if current.status != Status::Draft.as_str() || current.pending_request.is_some() {
            return Ok(Err(PaymentError::NotEditable));
        }
        if current.updated_at != seen {
            return Ok(Err(PaymentError::Busy));
        }
        ap_payment_allocations::Entity::delete_many()
            .filter(ap_payment_allocations::Column::ApPaymentId.eq(id))
            .exec(&txn)
            .await?;
        let new = checked.new;
        let mut row = current.into_active_model();
        row.vendor_id = ActiveValue::set(new.vendor_id);
        row.cash_account_id = ActiveValue::set(new.funding.cash_account_id());
        row.credit_card_id = ActiveValue::set(new.funding.credit_card_id());
        row.purchase_order_id = ActiveValue::set(new.purchase_order_id);
        row.payment_date = ActiveValue::set(new.payment_date);
        row.currency = ActiveValue::set(new.currency);
        row.amount = ActiveValue::set(new.amount);
        row.method = ActiveValue::set(new.method);
        row.reference = ActiveValue::set(new.reference);
        let payment = row.update(&txn).await?;
        store_drafts(&txn, &payment, &checked.shares).await?;
        txn.commit().await?;
        Ok(Ok(payment))
    }
}
