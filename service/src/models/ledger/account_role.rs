use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// What a ledger account stands for in a plan, so an account accounting
/// refuses can be named in the error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// The ledger account of a cash account.
    Cash,
    /// The liability account of a credit card.
    Card,
    Receivable,
    Unearned,
    Payable,
    Advance,
}

/// One account of a plan and its role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountRole {
    pub account_id: Uuid,
    pub role: Role,
}
