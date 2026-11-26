use uuid::Uuid;

/// A cash account as accounting describes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeerCashAccount {
    /// The ledger account its balance is kept in.
    pub gl_account_id: Uuid,
    /// Active, and its ledger account takes postings: money can move through
    /// it. Otherwise a payment refuses it (`unknown_cash_account`).
    pub usable: bool,
}
