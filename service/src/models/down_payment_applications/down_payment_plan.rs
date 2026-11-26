use sea_orm::prelude::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::models::ledger::Pending;

/// One down payment's share of the bill, as planned.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedShare {
    pub allocation_id: Uuid,
    pub ap_payment_id: Uuid,
    pub amount: Decimal,
}

/// What a pending application stores in `request`: the shares and the
/// journal calls that book them, in the same order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownPaymentPlan {
    pub shares: Vec<PlannedShare>,
    pub pending: Pending,
}
