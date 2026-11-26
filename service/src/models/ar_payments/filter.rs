use chrono::{DateTime, Utc};
use uuid::Uuid;

/// What to leave out of a list.
#[derive(Debug, Default)]
pub struct Filter {
    pub customer_id: Option<Uuid>,
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,
}
