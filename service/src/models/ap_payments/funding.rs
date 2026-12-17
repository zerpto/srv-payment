use uuid::Uuid;

use super::Model;

/// Where the money of a vendor payment came from (`paid_via`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Funding {
    CashAccount(Uuid),
    CreditCard(Uuid),
}

impl Funding {
    #[must_use]
    pub const fn cash_account_id(self) -> Option<Uuid> {
        match self {
            Self::CashAccount(id) => Some(id),
            Self::CreditCard(_) => None,
        }
    }

    #[must_use]
    pub const fn credit_card_id(self) -> Option<Uuid> {
        match self {
            Self::CreditCard(id) => Some(id),
            Self::CashAccount(_) => None,
        }
    }
}

impl Model {
    /// The stored `paid_via`. A row always has exactly one (a check
    /// constraint).
    #[must_use]
    pub const fn funding(&self) -> Funding {
        match (self.cash_account_id, self.credit_card_id) {
            (Some(id), _) => Funding::CashAccount(id),
            (None, Some(id)) => Funding::CreditCard(id),
            (None, None) => Funding::CashAccount(Uuid::nil()),
        }
    }
}
