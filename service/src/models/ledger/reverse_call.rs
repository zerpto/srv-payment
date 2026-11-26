use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::Source;

/// `JournalEntries/ReverseJournalEntry` for one source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReverseCall {
    pub source: Source,
    pub source_id: Uuid,
    pub date: NaiveDate,
}
