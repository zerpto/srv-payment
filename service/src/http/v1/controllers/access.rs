use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::{problem::Problem, session::CurrentSession};

use crate::http::ids::{self, ids};

/// What a handler needs the caller to be allowed to do. The keys are the
/// monolith's `ar.*` and `ap.*`, under this extension's
/// `zerpto.payment.` namespace (declared in `manifest.yaml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    ArRead,
    ArManage,
    ApRead,
    ApManage,
}

impl Access {
    /// The permission keys, any of which is enough.
    #[must_use]
    pub const fn keys(self) -> &'static [&'static str] {
        match self {
            Self::ArRead => &["zerpto.payment.ar.read", "zerpto.payment.ar.manage"],
            Self::ArManage => &["zerpto.payment.ar.manage"],
            Self::ApRead => &["zerpto.payment.ap.read", "zerpto.payment.ap.manage"],
            Self::ApManage => &["zerpto.payment.ap.manage"],
        }
    }

    /// Asks IAM whether the caller may do this in their tenant (never cached),
    /// and returns the tenant to scope every query by.
    ///
    /// # Errors
    ///
    /// `403 tenant_required`, `403 permission_denied` and the other
    /// authorizer refusals, `503 iam_unavailable`, or `401` when the token
    /// carries an id that is not a tenant id.
    pub async fn require(
        self,
        session: &CurrentSession,
        ctx: &AppContext,
    ) -> Result<Uuid, Problem> {
        session.require_any(ctx, self.keys()).await?;
        ids(ids::TENANT)
            .parse(session.require_tenant()?)
            .ok_or_else(|| {
                Problem::unauthorized("invalid_token", "Missing, invalid or expired access token.")
            })
    }
}
