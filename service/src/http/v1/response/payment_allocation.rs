use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// What a payment applies to one invoice or bill (`PaymentAllocation`).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct PaymentAllocation {
    pub invoice_id: String,
    /// Decimal string, two decimals.
    pub amount: String,
}
