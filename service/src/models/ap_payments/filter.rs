use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::Status;

/// What to leave out of a list.
#[derive(Debug, Default)]
pub struct Filter {
    pub status: Option<Status>,
    pub vendor_id: Option<Uuid>,
    pub purchase_order_id: Option<Uuid>,
    /// `true`: only payments with a balance left; `false`: only those without.
    pub has_unallocated: Option<bool>,
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,
}
