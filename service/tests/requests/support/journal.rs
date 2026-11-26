use uuid::Uuid;
use zerpto_proto::accounting::v1::PostJournalEntryRequest;

/// One entry the accounting stand-in booked.
#[derive(Debug, Clone)]
pub struct Entry {
    pub journal_entry_id: Uuid,
    pub request: PostJournalEntryRequest,
    /// Set once reversed.
    pub reversal_entry_id: Option<Uuid>,
    pub reversal_date: Option<String>,
}
