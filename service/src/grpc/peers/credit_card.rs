use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::accounting::v1::{
    credit_cards_client::CreditCardsClient, BatchGetCreditCardsRequest, CreditCardStatus,
};

use super::{Peer, PeerClients, PeerCreditCard};

/// The tenant's credit card, from accounting; `None` when the tenant has none
/// with this id.
///
/// # Errors
///
/// `503 accounting_unavailable`.
pub async fn credit_card(
    ctx: &AppContext,
    tenant_id: Uuid,
    credit_card_id: Uuid,
) -> Result<Option<PeerCreditCard>, Problem> {
    let mut client =
        CreditCardsClient::new(PeerClients::require(ctx, Peer::Accounting)?.accounting);
    let reply = client
        .batch_get_credit_cards(BatchGetCreditCardsRequest {
            tenant_id: tenant_id.to_string(),
            credit_card_ids: vec![credit_card_id.to_string()],
        })
        .await
        .map_err(|status| Peer::Accounting.failed(&status))?
        .into_inner();
    let wanted = credit_card_id.to_string();
    let Some(card) = reply
        .credit_cards
        .into_iter()
        .find(|card| card.credit_card_id == wanted)
    else {
        return Ok(None);
    };
    if card.status() == CreditCardStatus::Unspecified {
        return Err(Peer::Accounting.broken("no credit card status"));
    }
    Ok(Some(PeerCreditCard {
        active: card.status() == CreditCardStatus::Active,
        gl_account_id: Peer::Accounting.uuid(&card.gl_account_id)?,
        accepts_postings: card.accepts_postings,
        credit_limit: card
            .credit_limit
            .as_deref()
            .map(|limit| Peer::Accounting.decimal(limit))
            .transpose()?,
        balance: Peer::Accounting.decimal(&card.balance)?,
    }))
}
