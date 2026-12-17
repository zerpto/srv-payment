use axum::http::{HeaderMap, StatusCode};
use loco_rs::prelude::*;
use zerpto_core::{
    http::{idempotency::IdempotencyKey, problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::respond::respond;
use crate::{
    http::{
        ids::{self, ids},
        v1::{controllers::Access, requests::ap_payments::CreateApPaymentRequest},
    },
    models::ap_payments::Model,
};

/// `POST /v1/ap/payments` (`createApPayment`): record a draft. With an
/// `Idempotency-Key`, a retry returns the same draft.
///
/// # Errors
///
/// `403` without the permission to manage vendor payments, `422` for invalid
/// input or a draft that is refused, `503` when a peer (IAM, partner,
/// invoicing, accounting) cannot answer.
#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<CreateApPaymentRequest>,
) -> ApiResult {
    let tenant_id = Access::ApManage.require(&session, &ctx).await?;
    let new = body.into_domain()?;

    let key = IdempotencyKey::from_headers(&headers, "ap-payments", &tenant_id.to_string())?;
    if let Some(key) = &key {
        if let Some(id) = key.recall(&ctx).await? {
            if let Some(id) = ids(ids::AP_PAYMENT).parse(&id) {
                if let Some(payment) = Model::find_for_tenant(&ctx.db, tenant_id, id).await? {
                    return respond(&ctx, StatusCode::CREATED, payment).await;
                }
            }
        }
    }

    // The peers are asked before the transaction opens.
    let checked = new.check_draft(&ctx, tenant_id).await??;
    let payment = Model::create(&ctx.db, tenant_id, checked).await?;
    if let Some(key) = &key {
        key.remember(&ctx, &ids(ids::AP_PAYMENT).encode(&payment.id))
            .await?;
    }
    respond(&ctx, StatusCode::CREATED, payment).await
}
