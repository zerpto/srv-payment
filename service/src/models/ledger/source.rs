use serde::{Deserialize, Serialize};
use zerpto_proto::accounting::v1::JournalSourceType;

/// What kind of this service's documents a journal entry books. With the
/// document's id it is accounting's key for a retry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// A customer payment: Dr cash, Cr receivable and unearned revenue.
    ArPayment,
    /// A vendor payment: Dr vendor advances, Cr cash or the card.
    ApPayment,
    /// One allocation of a vendor payment to a bill: Dr payable, Cr vendor
    /// advances.
    ApPaymentAllocation,
}

impl Source {
    #[must_use]
    pub const fn proto(self) -> JournalSourceType {
        match self {
            Self::ArPayment => JournalSourceType::ArPayment,
            Self::ApPayment => JournalSourceType::ApPayment,
            Self::ApPaymentAllocation => JournalSourceType::ApPaymentAllocation,
        }
    }
}
