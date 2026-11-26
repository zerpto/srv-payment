use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// One line of `allocations` in a request: an amount for one invoice or bill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewAllocation {
    pub invoice_id: Uuid,
    /// Above zero, at most two decimals.
    pub amount: Decimal,
}
