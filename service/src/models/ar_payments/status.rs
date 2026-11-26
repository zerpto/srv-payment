/// Where a customer payment stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Written, its journal entry asked for and not yet known to be booked.
    /// Not shown by the API.
    Posting,
    Posted,
}

impl Status {
    /// As stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Posting => "posting",
            Self::Posted => "posted",
        }
    }
}
