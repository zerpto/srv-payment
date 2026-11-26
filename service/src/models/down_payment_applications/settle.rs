use loco_rs::{app::AppContext, prelude::*};
use sea_orm::TransactionTrait;
use zerpto_core::http::problem::Problem;

use super::{Column, DownPaymentOutcome, DownPaymentPlan, Entity, Model};
use crate::{
    grpc::peers::Peer,
    models::{
        ap_payment_allocations,
        ledger::{self, Attempt, DriveOutcome, Refusal, Role, Table},
    },
};

impl Model {
    /// Sends the stored journal calls of a pending application that
    /// `attempt` holds, then records it as applied, or, when accounting
    /// refused, deletes it and its allocations (nothing is left booked).
    ///
    /// # Errors
    ///
    /// `503` when accounting does not answer: the application stays pending,
    /// the lease is given back, and the same request again (or
    /// `payment:resume`) finishes it.
    pub(super) async fn settle(
        ctx: &AppContext,
        row: Self,
        attempt: Attempt,
    ) -> Result<DownPaymentOutcome, Problem> {
        if let Some(applied) = row.applied()? {
            return Ok(DownPaymentOutcome::Applied(applied));
        }
        let plan: DownPaymentPlan =
            serde_json::from_value(row.request.clone()).map_err(ModelError::wrap)?;
        let outcome = match ledger::drive(ctx, row.tenant_id, &plan.pending.calls).await {
            Ok(outcome) => outcome,
            Err(problem) => {
                ledger::release(&ctx.db, Table::DownPaymentApplications, row.id, attempt).await?;
                return Err(problem);
            }
        };
        match outcome {
            DriveOutcome::Done(answers) => {
                Self::finish(&ctx.db, row.id, attempt, &plan, &answers).await
            }
            DriveOutcome::Refused(refusal) | DriveOutcome::Stuck(refusal) => {
                Self::abort(&ctx.db, row.id, attempt, &plan).await?;
                Ok(match refusal {
                    Refusal::PeriodClosed => DownPaymentOutcome::PeriodClosed,
                    Refusal::CurrencyMismatch => DownPaymentOutcome::CurrencyMismatch,
                    Refusal::AccountRefused(ids) => match plan.pending.role_of(&ids) {
                        Some(Role::Payable) => DownPaymentOutcome::PayableAccountMissing,
                        _ => DownPaymentOutcome::AdvanceAccountMissing,
                    },
                    // An earlier attempt was rolled back; the row is gone now,
                    // so the same request again starts afresh.
                    Refusal::RolledBack | Refusal::NotFound => {
                        return Err(Peer::Accounting.unavailable())
                    }
                })
            }
        }
    }

    /// Deletes a refused application and its allocations, unless another
    /// request took it over meanwhile.
    async fn abort(
        db: &DatabaseConnection,
        id: Uuid,
        attempt: Attempt,
        plan: &DownPaymentPlan,
    ) -> ModelResult<()> {
        let txn = db.begin().await?;
        let held = Entity::find()
            .filter(Column::Id.eq(id))
            .filter(Column::PendingAttempt.eq(attempt.token))
            .lock_exclusive()
            .one(&txn)
            .await?;
        if held.is_some() {
            ap_payment_allocations::Entity::delete_many()
                .filter(
                    ap_payment_allocations::Column::Id.is_in(plan.pending.allocation_ids.clone()),
                )
                .exec(&txn)
                .await?;
            Entity::delete_by_id(id).exec(&txn).await?;
        }
        txn.commit().await?;
        Ok(())
    }
}
