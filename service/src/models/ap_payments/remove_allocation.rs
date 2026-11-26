use std::collections::BTreeSet;

use loco_rs::{app::AppContext, prelude::*};
use sea_orm::TransactionTrait;
use zerpto_core::http::problem::Problem;

use super::{Model, PaymentError, Settled, Status};
use crate::{
    grpc::peers,
    models::{
        ap_payment_allocations::{self, AllocationStatus},
        ledger::{LedgerCall, Operation, Pending, ReverseCall, Source},
    },
};

impl Model {
    /// Takes back every booked allocation of a posted payment to one bill,
    /// on the tenant's today: reverses each one's entry, deletes them (the
    /// bill owes again, the payment holds the amount as a vendor advance
    /// again) and publishes `vendor_payment.allocation_removed`.
    ///
    /// # Errors
    ///
    /// `503` when a peer cannot answer (a retry finishes what was started).
    /// `Ok(Err(..))` says why it was refused.
    pub async fn remove_allocation(
        ctx: &AppContext,
        tenant_id: Uuid,
        id: Uuid,
        bill_id: Uuid,
    ) -> Result<Result<(), PaymentError>, Problem> {
        match Self::resume(ctx, tenant_id, id).await? {
            Settled::Busy => return Ok(Err(PaymentError::Busy)),
            Settled::Finished {
                operation: Operation::RemoveAllocation,
                result,
            } => return Ok(result),
            Settled::Nothing | Settled::Finished { .. } => {}
        }
        let Some(payment) = Self::find_for_tenant(&ctx.db, tenant_id, id).await? else {
            return Err(Problem::not_found("No such payment."));
        };
        if payment.status != Status::Posted.as_str() {
            return Ok(Err(PaymentError::NotPosted));
        }
        let booked = Self::booked_to(&ctx.db, id, bill_id).await?;
        if booked.is_empty() {
            return Ok(Err(PaymentError::AllocationNotFound));
        }
        let today = peers::tenant(ctx, tenant_id).await?.today();
        let dates: BTreeSet<_> = booked
            .iter()
            .map(|row| row.allocated_on)
            .chain([today])
            .collect();
        for date in dates {
            if peers::period_closed(ctx, tenant_id, date).await? {
                return Ok(Err(PaymentError::PeriodClosed));
            }
        }

        let txn = ctx.db.begin().await?;
        let current = Self::lock(&txn, tenant_id, id).await?;
        if current.status != Status::Posted.as_str() {
            return Ok(Err(PaymentError::NotPosted));
        }
        if current.pending_request.is_some() {
            return Ok(Err(PaymentError::Busy));
        }
        let rows = Self::booked_to(&txn, id, bill_id).await?;
        if rows.is_empty() {
            return Ok(Err(PaymentError::AllocationNotFound));
        }
        if rows
            .iter()
            .any(|row| !booked.iter().any(|seen| seen.id == row.id))
        {
            // Applied again meanwhile: its period was not checked.
            return Ok(Err(PaymentError::Busy));
        }
        let plan = Pending {
            operation: Operation::RemoveAllocation,
            date: today,
            allocation_ids: rows.iter().map(|row| row.id).collect(),
            calls: rows
                .iter()
                .map(|row| {
                    LedgerCall::Reverse(ReverseCall {
                        source: Source::ApPaymentAllocation,
                        source_id: row.id,
                        date: today,
                    })
                })
                .collect(),
            accounts: Vec::new(),
        };
        let (held, attempt) = current.hold(&txn, &plan).await?;
        txn.commit().await?;
        Ok(Self::settle(ctx, tenant_id, held, attempt)
            .await?
            .map(|_| ()))
    }

    /// The booked allocations of payment `id` to `bill_id`, oldest first.
    async fn booked_to<C: ConnectionTrait>(
        db: &C,
        id: Uuid,
        bill_id: Uuid,
    ) -> ModelResult<Vec<ap_payment_allocations::Model>> {
        Ok(ap_payment_allocations::Entity::find()
            .filter(ap_payment_allocations::Column::ApPaymentId.eq(id))
            .filter(ap_payment_allocations::Column::ApInvoiceId.eq(bill_id))
            .filter(ap_payment_allocations::Column::Status.eq(AllocationStatus::Booked.as_str()))
            .order_by_asc(ap_payment_allocations::Column::Id)
            .all(db)
            .await?)
    }
}
