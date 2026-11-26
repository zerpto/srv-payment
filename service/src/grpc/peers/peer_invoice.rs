use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// A customer invoice or vendor bill as invoicing describes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeerInvoice {
    /// The customer billed, or the vendor that sent the bill.
    pub party_id: Uuid,
    /// Posted or partially paid: it takes money.
    pub payable: bool,
    pub currency: String,
    /// What it still owes. It follows payment's events, so it can lag behind
    /// a payment just made.
    pub amount_due: Decimal,
}
