use std::collections::HashMap;

use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::accounting::v1::{
    accounts_client::AccountsClient, ControlAccountRole, GetControlAccountsRequest,
};

use super::{Peer, PeerClients};

/// The accounts that fill the roles asked for.
///
/// A role is missing when the tenant's chart has no account for it, or the
/// account takes no postings: the payment then refuses
/// (`receivable_account_missing` and the like).
#[derive(Debug, Clone, Default)]
pub struct ControlAccounts(HashMap<i32, Uuid>);

impl ControlAccounts {
    /// The usable account filling `role`, if any.
    #[must_use]
    pub fn get(&self, role: ControlAccountRole) -> Option<Uuid> {
        self.0.get(&(role as i32)).copied()
    }
}

/// Which accounts fill `roles` (no duplicates, never empty) in the tenant's
/// chart, from accounting.
///
/// # Errors
///
/// `503 accounting_unavailable`.
pub async fn control_accounts(
    ctx: &AppContext,
    tenant_id: Uuid,
    roles: &[ControlAccountRole],
) -> Result<ControlAccounts, Problem> {
    let mut client = AccountsClient::new(PeerClients::require(ctx, Peer::Accounting)?.accounting);
    let reply = client
        .get_control_accounts(GetControlAccountsRequest {
            tenant_id: tenant_id.to_string(),
            roles: roles.iter().map(|role| *role as i32).collect(),
        })
        .await
        .map_err(|status| Peer::Accounting.failed(&status))?
        .into_inner();
    let mut found = HashMap::new();
    for account in reply.control_accounts {
        if let (Some(id), true) = (account.account_id.as_deref(), account.accepts_postings) {
            found.insert(account.role, Peer::Accounting.uuid(id)?);
        }
    }
    Ok(ControlAccounts(found))
}
