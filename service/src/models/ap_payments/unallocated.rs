use loco_rs::prelude::*;
use sea_orm::prelude::Decimal;

use super::Model;
use crate::models::ap_payment_allocations::{Column, Entity};

impl Model {
    /// What is left of the payment once every allocation it has (also those
    /// still pending) is taken off.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub(crate) async fn unallocated<C: ConnectionTrait>(&self, db: &C) -> ModelResult<Decimal> {
        let allocated: Decimal = Entity::find()
            .filter(Column::ApPaymentId.eq(self.id))
            .all(db)
            .await?
            .iter()
            .map(|allocation| allocation.amount)
            .sum();
        Ok(self.amount - allocated)
    }
}
