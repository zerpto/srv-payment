use uuid::Uuid;

/// Why accounting booked nothing for a call. Each operation turns it into its
/// own error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    PeriodClosed,
    CurrencyMismatch,
    /// An account is not the tenant's, archived or a grouping account.
    AccountRefused(Vec<Uuid>),
    /// The source was booked and reversed by an earlier attempt that was
    /// rolled back.
    RolledBack,
    /// A reversal found no entry for the source.
    NotFound,
}
