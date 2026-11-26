/// Where a vendor payment stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Can be changed, cancelled or confirmed. Nothing booked.
    Draft,
    /// Booked; can be applied to more bills, or voided.
    Posted,
    /// A draft dropped. Nothing booked.
    Cancelled,
    /// A posted payment reversed.
    Void,
}

impl Status {
    pub const ALL: [Self; 4] = [Self::Draft, Self::Posted, Self::Cancelled, Self::Void];

    /// As stored and as the API shows it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Posted => "posted",
            Self::Cancelled => "cancelled",
            Self::Void => "void",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|status| status.as_str() == value)
    }
}
