/// Where the application of down payments to one bill stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Allocations written and their entries asked for; not yet known to be
    /// booked.
    Pending,
    /// Done: `response` holds the answer.
    Applied,
}

impl Status {
    /// As stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Applied => "applied",
        }
    }
}
