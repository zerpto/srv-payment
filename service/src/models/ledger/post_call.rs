use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{JournalLine, Source};

/// `JournalEntries/PostJournalEntry` for one source, as stored in a plan so a
/// retry sends exactly the same request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostCall {
    pub source: Source,
    pub source_id: Uuid,
    pub date: NaiveDate,
    pub description: String,
    pub currency: String,
    pub lines: Vec<JournalLine>,
}
