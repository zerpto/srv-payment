use chrono::{DateTime, Duration, FixedOffset, Utc};
use uuid::Uuid;

/// One request's hold on a pending change: while it lasts no other request
/// sends its calls, so a refusal cannot arrive beside an attempt that
/// succeeds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attempt {
    pub token: Uuid,
}

impl Attempt {
    /// How long a hold lasts when the request never gives it up (a crash). A
    /// gRPC call times out well before this.
    const LEASE_SECONDS: i64 = 60;

    #[must_use]
    pub fn new() -> Self {
        Self {
            token: Uuid::now_v7(),
        }
    }

    /// When a hold taken now runs out.
    #[must_use]
    pub fn expiry() -> DateTime<FixedOffset> {
        (Utc::now() + Duration::seconds(Self::LEASE_SECONDS)).fixed_offset()
    }

    /// Whether a hold that runs out at `until` is still on.
    #[must_use]
    pub fn is_held(until: Option<DateTime<FixedOffset>>) -> bool {
        until.is_some_and(|until| until > Utc::now())
    }
}

impl Default for Attempt {
    fn default() -> Self {
        Self::new()
    }
}
