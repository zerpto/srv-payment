use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::{helpers::format_amount, http::problem::Problem};
use zerpto_proto::accounting::v1::{
    journal_entries_client::JournalEntriesClient, JournalLine, JournalPostingOutcome,
    PostJournalEntryRequest,
};

use super::{Peer, PeerClients};
use crate::models::ledger::{Answer, PostCall, Refusal};

/// Books the entry of `call` through accounting. Safe to repeat: the same call
/// again answers the first entry.
///
/// # Errors
///
/// `503 accounting_unavailable` when accounting cannot answer (whether the
/// entry was booked is then unknown: repeat the same call), or answers a
/// conflict with what it holds for the source.
pub async fn post_journal_entry(
    ctx: &AppContext,
    tenant_id: Uuid,
    call: &PostCall,
) -> Result<Result<Answer, Refusal>, Problem> {
    let mut client =
        JournalEntriesClient::new(PeerClients::require(ctx, Peer::Accounting)?.accounting);
    let reply = client
        .post_journal_entry(PostJournalEntryRequest {
            tenant_id: tenant_id.to_string(),
            source_type: call.source.proto() as i32,
            source_id: call.source_id.to_string(),
            date: call.date.format("%Y-%m-%d").to_string(),
            description: call.description.clone(),
            currency: call.currency.clone(),
            lines: call
                .lines
                .iter()
                .map(|line| JournalLine {
                    account_id: line.account_id.to_string(),
                    description: None,
                    debit: format_amount(&line.debit),
                    credit: format_amount(&line.credit),
                })
                .collect(),
        })
        .await
        .map_err(|status| Peer::Accounting.failed(&status))?
        .into_inner();
    let rejected = || {
        reply
            .rejected_account_ids
            .iter()
            .filter_map(|id| Uuid::parse_str(id).ok())
            .collect::<Vec<_>>()
    };
    Ok(match reply.outcome() {
        JournalPostingOutcome::Posted => {
            let id = reply
                .journal_entry_id
                .as_deref()
                .ok_or_else(|| Peer::Accounting.broken("posted without an entry id"))?;
            Ok(Answer::Posted {
                journal_entry_id: Peer::Accounting.uuid(id)?,
            })
        }
        JournalPostingOutcome::PeriodClosed => Err(Refusal::PeriodClosed),
        JournalPostingOutcome::CurrencyMismatch => Err(Refusal::CurrencyMismatch),
        JournalPostingOutcome::UnknownAccount | JournalPostingOutcome::AccountNotPostable => {
            Err(Refusal::AccountRefused(rejected()))
        }
        // This source was posted and then reversed: an earlier attempt was
        // rolled back. Rolled back again by the caller.
        JournalPostingOutcome::SourceReversed => Err(Refusal::RolledBack),
        JournalPostingOutcome::SourceConflict => {
            tracing::error!(source_id = %call.source_id, "accounting holds a different entry for this source");
            return Err(Peer::Accounting.broken("source conflict"));
        }
        JournalPostingOutcome::Unspecified => {
            return Err(Peer::Accounting.broken("no posting outcome"))
        }
    })
}
