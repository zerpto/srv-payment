use sea_orm::prelude::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The share of one down payment applied to the bill.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppliedDownPayment {
    pub ap_payment_id: Uuid,
    pub amount: Decimal,
    pub journal_entry_id: Uuid,
}

/// What was applied to a bill: what `response` stores.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Applied {
    pub applied_amount: Decimal,
    /// Oldest payment first.
    pub allocations: Vec<AppliedDownPayment>,
    /// Not stored: set when a repeat answers the stored result.
    #[serde(skip)]
    pub replayed: bool,
}
