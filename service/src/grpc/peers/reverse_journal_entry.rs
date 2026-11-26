use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::accounting::v1::{
    journal_entries_client::JournalEntriesClient, JournalReversalOutcome,
    ReverseJournalEntryRequest,
};

use super::{Peer, PeerClients};
use crate::models::ledger::{Answer, Refusal, ReverseCall};

/// Reverses the entry of `call`'s source through accounting. Safe to repeat:
/// a source is reversed once, and a repeat answers that reversal.
///
/// # Errors
///
/// `503 accounting_unavailable` when accounting cannot answer (repeat the same
/// call to find out).
pub async fn reverse_journal_entry(
    ctx: &AppContext,
    tenant_id: Uuid,
    call: &ReverseCall,
) -> Result<Result<Answer, Refusal>, Problem> {
    let mut client =
        JournalEntriesClient::new(PeerClients::require(ctx, Peer::Accounting)?.accounting);
    let reply = client
        .reverse_journal_entry(ReverseJournalEntryRequest {
            tenant_id: tenant_id.to_string(),
            source_type: call.source.proto() as i32,
            source_id: call.source_id.to_string(),
            date: call.date.format("%Y-%m-%d").to_string(),
        })
        .await
        .map_err(|status| Peer::Accounting.failed(&status))?
        .into_inner();
    Ok(match reply.outcome() {
        JournalReversalOutcome::Reversed => {
            let entry = reply
                .journal_entry_id
                .as_deref()
                .ok_or_else(|| Peer::Accounting.broken("reversed without an entry id"))?;
            let reversal = reply
                .reversal_entry_id
                .as_deref()
                .ok_or_else(|| Peer::Accounting.broken("reversed without a reversal id"))?;
            Ok(Answer::Reversed {
                journal_entry_id: Peer::Accounting.uuid(entry)?,
                reversal_entry_id: Peer::Accounting.uuid(reversal)?,
            })
        }
        JournalReversalOutcome::PeriodClosed => Err(Refusal::PeriodClosed),
        JournalReversalOutcome::NotFound => Err(Refusal::NotFound),
        JournalReversalOutcome::Unspecified => {
            return Err(Peer::Accounting.broken("no reversal outcome"))
        }
    })
}
