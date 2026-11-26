use std::collections::HashMap;

use loco_rs::prelude::*;

use super::{Detail, Model};
use crate::models::_entities::ar_payment_allocations::{self, Column, Entity};

impl Model {
    /// Loads the allocations of each payment, in the order given.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn details<C: ConnectionTrait>(
        db: &C,
        payments: Vec<Self>,
    ) -> ModelResult<Vec<Detail>> {
        if payments.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<Uuid> = payments.iter().map(|p| p.id).collect();
        let mut stored: HashMap<Uuid, Vec<ar_payment_allocations::Model>> = HashMap::new();
        for allocation in Entity::find()
            .filter(Column::ArPaymentId.is_in(ids))
            .order_by_asc(Column::Id)
            .all(db)
            .await?
        {
            stored
                .entry(allocation.ar_payment_id)
                .or_default()
                .push(allocation);
        }
        Ok(payments
            .into_iter()
            .map(|payment| Detail {
                allocations: stored.remove(&payment.id).unwrap_or_default(),
                payment,
            })
            .collect())
    }

    /// [`Model::details`] of one payment.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn detail<C: ConnectionTrait>(db: &C, payment: Self) -> ModelResult<Detail> {
        Self::details(db, vec![payment])
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| ModelError::msg("the payment was not stored"))
    }
}
