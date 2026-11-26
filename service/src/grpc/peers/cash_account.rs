use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::accounting::v1::{
    cash_accounts_client::CashAccountsClient, BatchGetCashAccountsRequest, CashAccountStatus,
};

use super::{Peer, PeerCashAccount, PeerClients};

/// The tenant's cash account, from accounting; `None` when the tenant has
/// none with this id.
///
/// # Errors
///
/// `503 accounting_unavailable`.
pub async fn cash_account(
    ctx: &AppContext,
    tenant_id: Uuid,
    cash_account_id: Uuid,
) -> Result<Option<PeerCashAccount>, Problem> {
    let mut client =
        CashAccountsClient::new(PeerClients::require(ctx, Peer::Accounting)?.accounting);
    let reply = client
        .batch_get_cash_accounts(BatchGetCashAccountsRequest {
            tenant_id: tenant_id.to_string(),
            cash_account_ids: vec![cash_account_id.to_string()],
        })
        .await
        .map_err(|status| Peer::Accounting.failed(&status))?
        .into_inner();
    let wanted = cash_account_id.to_string();
    let Some(found) = reply
        .cash_accounts
        .into_iter()
        .find(|account| account.cash_account_id == wanted)
    else {
        return Ok(None);
    };
    if found.status() == CashAccountStatus::Unspecified {
        return Err(Peer::Accounting.broken("no cash account status"));
    }
    Ok(Some(PeerCashAccount {
        gl_account_id: Peer::Accounting.uuid(&found.gl_account_id)?,
        usable: found.status() == CashAccountStatus::Active && found.accepts_postings,
    }))
}
