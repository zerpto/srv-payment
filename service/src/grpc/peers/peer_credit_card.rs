use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// A company credit card as accounting describes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeerCreditCard {
    /// Takes new charges (`credit_card_archived` otherwise).
    pub active: bool,
    /// The liability ledger account a charge is credited to.
    pub gl_account_id: Uuid,
    /// Its ledger account takes postings (`unknown_credit_card` otherwise).
    pub accepts_postings: bool,
    /// `None` when no limit is tracked: then any charge fits.
    pub credit_limit: Option<Decimal>,
    /// What is owed on the card now.
    pub balance: Decimal,
}

impl PeerCreditCard {
    /// Whether charging `amount` keeps the card within its limit.
    #[must_use]
    pub fn fits(&self, amount: Decimal) -> bool {
        self.credit_limit
            .is_none_or(|limit| self.balance + amount <= limit)
    }
}
