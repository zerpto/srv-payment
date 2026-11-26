use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Where the money of a vendor payment came from (`PaymentSource`): exactly
/// one is set.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct PaymentSource {
    pub cash_account_id: Option<String>,
    pub credit_card_id: Option<String>,
}
