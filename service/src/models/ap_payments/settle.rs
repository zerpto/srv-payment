use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{refusal_error::refusal_error, Model, PaymentError};
use crate::models::ledger::{self, Attempt, DriveOutcome, Pending, Table};

impl Model {
    /// Sends the stored calls of the payment's pending change that `attempt`
    /// holds, then finishes the change or, when accounting refused, undoes
    /// it (nothing of it is left booked).
    ///
    /// # Errors
    ///
    /// `503 accounting_unavailable` when accounting does not answer: the
    /// change stays pending, the lease is given back, and a retry (or
    /// `payment:resume`) finishes it.
    pub(super) async fn settle(
        ctx: &AppContext,
        tenant_id: Uuid,
        payment: Self,
        attempt: Attempt,
    ) -> Result<Result<Self, PaymentError>, Problem> {
        let Some(stored) = payment.pending_request.as_ref() else {
            return Ok(Ok(payment));
        };
        let plan = Pending::from_json(stored)?;
        let outcome = match ledger::drive(ctx, tenant_id, &plan.calls).await {
            Ok(outcome) => outcome,
            Err(problem) => {
                ledger::release(&ctx.db, Table::ApPayments, payment.id, attempt).await?;
                return Err(problem);
            }
        };
        match outcome {
            DriveOutcome::Done(answers) => {
                Ok(Self::finish(&ctx.db, tenant_id, payment.id, attempt, &plan, &answers).await?)
            }
            DriveOutcome::Refused(refusal) => {
                Self::abort(&ctx.db, tenant_id, payment.id, attempt, &plan).await?;
                Ok(Err(refusal_error(&plan, refusal)?))
            }
            DriveOutcome::Stuck(refusal) => {
                // Reversals went through that cannot be undone: the change
                // stays pending until the rest can be booked.
                tracing::error!(payment_id = %payment.id, ?refusal, "a pending change is stuck half-way");
                ledger::release(&ctx.db, Table::ApPayments, payment.id, attempt).await?;
                Ok(Err(refusal_error(&plan, refusal)?))
            }
        }
    }
}
