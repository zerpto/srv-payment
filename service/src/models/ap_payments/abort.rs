use loco_rs::prelude::*;
use sea_orm::{ActiveValue, TransactionTrait};

use super::Model;
use crate::models::{
    ap_payment_allocations::{self, AllocationStatus},
    ledger::{Attempt, Operation, Pending},
};

impl Model {
    /// Undoes a pending change accounting refused, once nothing of it is left
    /// booked, unless another request took it over meanwhile. A refused
    /// confirmation leaves the payment a draft whose allocations get new ids
    /// (accounting keeps the ids it saw reversed), a refused allocation is
    /// deleted, and a refused removal or void changed nothing here.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub(super) async fn abort(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        id: Uuid,
        attempt: Attempt,
        plan: &Pending,
    ) -> ModelResult<()> {
        let txn = db.begin().await?;
        let payment = Self::lock(&txn, tenant_id, id).await?;
        if payment.pending_attempt != Some(attempt.token) || payment.pending_request.is_none() {
            return Ok(());
        }
        let planned = ap_payment_allocations::Entity::find()
            .filter(ap_payment_allocations::Column::Id.is_in(plan.allocation_ids.clone()))
            .order_by_asc(ap_payment_allocations::Column::Id)
            .all(&txn)
            .await?;
        match plan.operation {
            Operation::Confirm => {
                for row in planned {
                    ap_payment_allocations::Entity::delete_by_id(row.id)
                        .exec(&txn)
                        .await?;
                    ap_payment_allocations::ActiveModel {
                        ap_payment_id: ActiveValue::set(row.ap_payment_id),
                        ap_invoice_id: ActiveValue::set(row.ap_invoice_id),
                        amount: ActiveValue::set(row.amount),
                        allocated_on: ActiveValue::set(row.allocated_on),
                        status: ActiveValue::set(AllocationStatus::Draft.as_str().to_string()),
                        cause: ActiveValue::set(row.cause),
                        journal_entry_id: ActiveValue::set(None),
                        ..Default::default()
                    }
                    .insert(&txn)
                    .await?;
                }
            }
            Operation::Allocate => {
                ap_payment_allocations::Entity::delete_many()
                    .filter(ap_payment_allocations::Column::Id.is_in(plan.allocation_ids.clone()))
                    .exec(&txn)
                    .await?;
            }
            Operation::RemoveAllocation | Operation::Void | Operation::Record => {}
        }
        let mut row = payment.into_active_model();
        row.pending_request = ActiveValue::set(None);
        row.pending_attempt = ActiveValue::set(None);
        row.pending_claimed_until = ActiveValue::set(None);
        row.update(&txn).await?;
        txn.commit().await?;
        Ok(())
    }
}
