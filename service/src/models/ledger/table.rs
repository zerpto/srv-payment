/// A table whose rows can hold a pending change under a lease: the columns
/// `pending_attempt` and `pending_claimed_until`, and a way to tell a row has
/// a change pending.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Table {
    ArPayments,
    ApPayments,
    DownPaymentApplications,
}

impl Table {
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::ArPayments => "ar_payments",
            Self::ApPayments => "ap_payments",
            Self::DownPaymentApplications => "down_payment_applications",
        }
    }

    /// The SQL condition of a row with a change pending.
    pub(super) const fn pending(self) -> &'static str {
        match self {
            Self::ArPayments | Self::ApPayments => "pending_request IS NOT NULL",
            Self::DownPaymentApplications => "status = 'pending'",
        }
    }
}
