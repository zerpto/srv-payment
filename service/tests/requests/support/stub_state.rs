use std::collections::HashMap;

use sea_orm::prelude::Decimal;
use zerpto_proto::accounting::v1::JournalPostingOutcome;

use super::Entry;

/// What a test can change or look at while the stand-ins run.
#[derive(Debug)]
pub struct StubState {
    /// Every peer but IAM's authorization answers `unimplemented`.
    pub peers_down: bool,
    /// `GetPeriodForDate` answers closed.
    pub period_closed: bool,
    /// What `Bill` still owes.
    pub bill_due: Decimal,
    /// What is owed on `CreditCard`.
    pub card_balance: Decimal,
    /// Booked entries by (source type, source id), in booking order.
    pub entries: Vec<((i32, String), Entry)>,
    /// Posts of this source type are refused with this outcome.
    pub refuse_posts: Option<(i32, JournalPostingOutcome)>,
    /// The next journal call is applied but its answer is lost.
    pub lose_next_reply: bool,
}

impl Default for StubState {
    fn default() -> Self {
        Self {
            peers_down: false,
            period_closed: false,
            bill_due: Decimal::from(1_000_000),
            card_balance: Decimal::from(1_000_000),
            entries: Vec::new(),
            refuse_posts: None,
            lose_next_reply: false,
        }
    }
}

impl StubState {
    pub fn entry_mut(&mut self, key: &(i32, String)) -> Option<&mut Entry> {
        self.entries
            .iter_mut()
            .find(|(k, _)| k == key)
            .map(|(_, entry)| entry)
    }

    #[allow(dead_code)]
    pub fn by_source(&self) -> HashMap<(i32, String), Entry> {
        self.entries.iter().cloned().collect()
    }
}
