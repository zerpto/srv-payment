use chrono::{NaiveDate, Utc};
use chrono_tz::Tz;

/// The few tenant settings payment needs, from IAM.
#[derive(Debug, Clone)]
pub struct TenantSettings {
    /// ISO 4217 code; every payment is in it.
    pub base_currency: String,
    /// Where the tenant's day starts and ends.
    pub timezone: Tz,
}

impl TenantSettings {
    /// The tenant's date now: what a void or an allocation made today is
    /// booked on.
    #[must_use]
    pub fn today(&self) -> NaiveDate {
        Utc::now().with_timezone(&self.timezone).date_naive()
    }
}
