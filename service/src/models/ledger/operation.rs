use serde::{Deserialize, Serialize};

/// The change a pending plan belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    /// A customer payment being recorded.
    Record,
    /// A draft vendor payment being posted.
    Confirm,
    /// More of a posted vendor payment being applied to bills.
    Allocate,
    /// Allocations being taken back from a bill.
    RemoveAllocation,
    /// A posted vendor payment being voided.
    Void,
}
