use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{roll_back, run, DriveOutcome, LedgerCall, RunOutcome};

/// Runs a plan. A refusal after some posts went through reverses them first,
/// so the change can be undone with nothing left booked.
///
/// # Errors
///
/// `503 accounting_unavailable` when a call gets no answer. The plan stays,
/// and the same plan again finishes it.
pub async fn drive(
    ctx: &AppContext,
    tenant_id: Uuid,
    calls: &[LedgerCall],
) -> Result<DriveOutcome, Problem> {
    match run(ctx, tenant_id, calls).await? {
        RunOutcome::Done(answers) => Ok(DriveOutcome::Done(answers)),
        RunOutcome::Refused { refusal, at } => {
            let done = &calls[..at];
            if done
                .iter()
                .any(|call| matches!(call, LedgerCall::Reverse(_)))
            {
                return Ok(DriveOutcome::Stuck(refusal));
            }
            roll_back(ctx, tenant_id, done).await?;
            Ok(DriveOutcome::Refused(refusal))
        }
    }
}
