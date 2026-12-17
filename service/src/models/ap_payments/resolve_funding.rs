use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{Funding, Model, PaymentError};
use crate::{grpc::peers, models::ledger::Role};

/// The ledger account the money of `payment` comes out of, with its role.
///
/// The refusal is returned when its cash account or credit card cannot take
/// the posting.
///
/// # Errors
///
/// `503` when a peer cannot answer.
pub(super) async fn resolve_funding(
    ctx: &AppContext,
    payment: &Model,
) -> Result<Result<(Uuid, Role), PaymentError>, Problem> {
    let tenant_id = payment.tenant_id;
    match payment.funding() {
        Funding::CashAccount(cash_id) => {
            let Some(cash) = peers::cash_account(ctx, tenant_id, cash_id)
                .await?
                .filter(|cash| cash.usable)
            else {
                return Ok(Err(PaymentError::UnknownCashAccount));
            };
            Ok(Ok((cash.gl_account_id, Role::Cash)))
        }
        Funding::CreditCard(card_id) => {
            let Some(card) = peers::credit_card(ctx, tenant_id, card_id)
                .await?
                .filter(|card| card.accepts_postings)
            else {
                return Ok(Err(PaymentError::UnknownCreditCard));
            };
            if !card.active {
                return Ok(Err(PaymentError::CreditCardArchived));
            }
            if !card.fits(payment.amount) {
                return Ok(Err(PaymentError::CreditLimitExceeded));
            }
            Ok(Ok((card.gl_account_id, Role::Card)))
        }
    }
}
