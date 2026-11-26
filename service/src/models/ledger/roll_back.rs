use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{LedgerCall, Refusal, ReverseCall};
use crate::grpc::peers::{self, Peer};

/// Reverses what the posts among `calls` booked, on their own dates, so a plan
/// that was refused half-way leaves nothing booked. A source that has no
/// entry is fine: it was never booked.
///
/// # Errors
///
/// `503 accounting_unavailable` when a reversal gets no answer or is refused
/// (its period closed meanwhile); the plan stays, and a retry rolls back
/// again.
pub async fn roll_back(
    ctx: &AppContext,
    tenant_id: Uuid,
    calls: &[LedgerCall],
) -> Result<(), Problem> {
    for call in calls.iter().rev() {
        let LedgerCall::Post(post) = call else {
            continue;
        };
        let reverse = ReverseCall {
            source: post.source,
            source_id: post.source_id,
            date: post.date,
        };
        match peers::reverse_journal_entry(ctx, tenant_id, &reverse).await? {
            Ok(_) | Err(Refusal::NotFound) => {}
            Err(refusal) => {
                tracing::error!(source_id = %post.source_id, ?refusal, "a rollback was refused");
                return Err(Peer::Accounting.unavailable());
            }
        }
    }
    Ok(())
}
