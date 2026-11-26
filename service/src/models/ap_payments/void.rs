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
    /// Voids a posted payment on the tenant's today: reverses the entry of
    /// every allocation it still has, then its own entry, deletes the
    /// allocations (each bill owes again), marks it `void` and publishes
    /// `vendor_payment.voided`. Voiding a void payment again answers it as it
    /// is.
    ///
    /// # Errors
    ///
    /// `503` when a peer cannot answer (a retry finishes what was started).
    /// `Ok(Err(..))` says why it was refused.
    pub async fn void(
        ctx: &AppContext,
        tenant_id: Uuid,
        id: Uuid,
    ) -> Result<Result<Self, PaymentError>, Problem> {
        match Self::resume(ctx, tenant_id, id).await? {
            Settled::Busy => return Ok(Err(PaymentError::Busy)),
            Settled::Finished {
                operation: Operation::Void,
                result: Err(err),
            } => return Ok(Err(err)),
            Settled::Nothing | Settled::Finished { .. } => {}
        }
        let Some(payment) = Self::find_for_tenant(&ctx.db, tenant_id, id).await? else {
            return Err(Problem::not_found("No such payment."));
        };
        if payment.status == Status::Void.as_str() {
            return Ok(Ok(payment));
        }
        if payment.status != Status::Posted.as_str() {
            return Ok(Err(PaymentError::NotVoidable));
        }
        let today = peers::tenant(ctx, tenant_id).await?.today();
        if peers::period_closed(ctx, tenant_id, today).await? {
            return Ok(Err(PaymentError::PeriodClosed));
        }

        let txn = ctx.db.begin().await?;
        let current = Self::lock(&txn, tenant_id, id).await?;
        if current.status != Status::Posted.as_str() {
            return Ok(Err(PaymentError::NotVoidable));
        }
        if current.pending_request.is_some() {
            return Ok(Err(PaymentError::Busy));
        }
        let rows = ap_payment_allocations::Entity::find()
            .filter(ap_payment_allocations::Column::ApPaymentId.eq(id))
            .order_by_asc(ap_payment_allocations::Column::Id)
            .all(&txn)
            .await?;
        // A down payment being applied to a bill right now.
        if rows
            .iter()
            .any(|row| row.status != AllocationStatus::Booked.as_str())
        {
            return Ok(Err(PaymentError::Busy));
        }
        let mut calls: Vec<LedgerCall> = rows
            .iter()
            .map(|row| {
                LedgerCall::Reverse(ReverseCall {
                    source: Source::ApPaymentAllocation,
                    source_id: row.id,
                    date: today,
                })
            })
            .collect();
        calls.push(LedgerCall::Reverse(ReverseCall {
            source: Source::ApPayment,
            source_id: id,
            date: today,
        }));
        let plan = Pending {
            operation: Operation::Void,
            date: today,
            allocation_ids: rows.iter().map(|row| row.id).collect(),
            calls,
            accounts: Vec::new(),
        };
        let (held, attempt) = current.hold(&txn, &plan).await?;
        txn.commit().await?;
        Self::settle(ctx, tenant_id, held, attempt).await
    }
}
