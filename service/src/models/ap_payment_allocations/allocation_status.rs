/// Where one allocation stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllocationStatus {
    /// Part of a draft payment; nothing booked.
    Draft,
    /// Its journal entry was asked for and is not yet known to be booked.
    Pending,
    /// Booked: `journal_entry_id` is set and the bill owes less.
    Booked,
}

impl AllocationStatus {
    /// As stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Pending => "pending",
            Self::Booked => "booked",
        }
    }
}
