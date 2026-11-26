use std::collections::HashMap;

use loco_rs::prelude::*;
use sea_orm::prelude::Decimal;

use super::{Detail, Model};
use crate::models::{
    ap_payment_allocations::{self, Column, Entity},
    Share,
};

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
        let mut stored: HashMap<Uuid, Vec<ap_payment_allocations::Model>> = HashMap::new();
        for row in Entity::find()
            .filter(Column::ApPaymentId.is_in(ids))
            .order_by_asc(Column::Id)
            .all(db)
            .await?
        {
            stored.entry(row.ap_payment_id).or_default().push(row);
        }
        Ok(payments
            .into_iter()
            .map(|payment| {
                let rows = stored.remove(&payment.id).unwrap_or_default();
                let mut allocations: Vec<Share> = Vec::new();
                for row in &rows {
                    match allocations
                        .iter_mut()
                        .find(|share| share.invoice_id == row.ap_invoice_id)
                    {
                        Some(share) => share.amount += row.amount,
                        None => allocations.push(Share {
                            invoice_id: row.ap_invoice_id,
                            amount: row.amount,
                        }),
                    }
                }
                let allocated: Decimal = rows.iter().map(|row| row.amount).sum();
                Detail {
                    unallocated: payment.amount - allocated,
                    payment,
                    rows,
                    allocations,
                }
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
