use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{Model, PaymentError};
use crate::{
    grpc::peers::Peer,
    models::ledger::{self, Attempt, DriveOutcome, Pending, Refusal, Role, Table},
};

impl Model {
    /// Sends the journal call of a payment in `posting` that `attempt` holds,
    /// then finishes it (`posted`) or, when accounting refuses, deletes it.
    ///
    /// # Errors
    ///
    /// `503 accounting_unavailable` when accounting does not answer: the
    /// payment stays in `posting`, the lease is given back, and the same
    /// request again (or `payment:resume`) finishes it.
    pub async fn settle(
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
                ledger::release(&ctx.db, Table::ArPayments, payment.id, attempt).await?;
                return Err(problem);
            }
        };
        match outcome {
            DriveOutcome::Done(answers) => {
                let Some(answer) = answers.first() else {
                    return Err(Peer::Accounting.broken("no answer for the payment"));
                };
                Model::finish(
                    &ctx.db,
                    tenant_id,
                    payment.id,
                    attempt,
                    answer.journal_entry_id(),
                )
                .await
                .map_err(Into::into)
            }
            DriveOutcome::Refused(refusal) | DriveOutcome::Stuck(refusal) => {
                Model::abort(&ctx.db, payment.id, attempt).await?;
                match refusal {
                    Refusal::PeriodClosed => Ok(Err(PaymentError::PeriodClosed)),
                    Refusal::CurrencyMismatch => Ok(Err(PaymentError::CurrencyMismatch)),
                    Refusal::AccountRefused(ids) => Ok(Err(match plan.role_of(&ids) {
                        Some(Role::Receivable) => PaymentError::ReceivableAccountMissing,
                        Some(Role::Unearned) => PaymentError::UnearnedAccountMissing,
                        _ => PaymentError::UnknownCashAccount,
                    })),
                    // An earlier attempt was rolled back: nothing is booked
                    // and the payment is gone, so a retry records it anew.
                    Refusal::RolledBack | Refusal::NotFound => Err(Peer::Accounting.unavailable()),
                }
            }
        }
    }
}
