use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{Answer, LedgerCall, Refusal};
use crate::grpc::peers;

/// How the calls of a plan went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunOutcome {
    /// Every call went through, one answer per call.
    Done(Vec<Answer>),
    /// The call at `at` was refused; those before it went through.
    Refused { refusal: Refusal, at: usize },
}

/// Makes `calls` in order, stopping at the first refusal. Never call it with a
/// transaction open.
///
/// # Errors
///
/// `503 accounting_unavailable` when a call gets no answer. What was booked
/// is then unknown: the same calls again find out.
pub async fn run(
    ctx: &AppContext,
    tenant_id: Uuid,
    calls: &[LedgerCall],
) -> Result<RunOutcome, Problem> {
    let mut answers = Vec::with_capacity(calls.len());
    for (at, call) in calls.iter().enumerate() {
        let answer = match call {
            LedgerCall::Post(post) => peers::post_journal_entry(ctx, tenant_id, post).await?,
            LedgerCall::Reverse(reverse) => {
                peers::reverse_journal_entry(ctx, tenant_id, reverse).await?
            }
        };
        match answer {
            Ok(answer) => answers.push(answer),
            Err(refusal) => return Ok(RunOutcome::Refused { refusal, at }),
        }
    }
    Ok(RunOutcome::Done(answers))
}
