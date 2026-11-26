use super::Applied;

/// The answer to `ApplyDownPayments`. Everything but `Applied` applied
/// nothing and recorded nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownPaymentOutcome {
    Applied(Applied),
    PeriodClosed,
    PayableAccountMissing,
    AdvanceAccountMissing,
    CurrencyMismatch,
}
