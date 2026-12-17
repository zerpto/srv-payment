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
        v1::{controllers::Access, requests::ar_payments::CreateArPaymentRequest},
    },
    models::ar_payments::{Model, Status},
};

/// `POST /v1/ar/payments` (`createArPayment`): record a customer payment
/// and post it at once.
///
/// The peers are asked first; the payment is written in `posting` before
/// accounting is asked to book it, so a lost answer never leaves an entry
/// without a payment. With an `Idempotency-Key`, a retry returns the same
/// payment (finishing it if the first attempt got no answer from accounting).
///
/// # Errors
///
/// `403` without the permission to manage customer payments, `422` for invalid
/// input or a payment that is refused, `503` when a peer (IAM, partner,
/// invoicing, accounting) cannot answer.
#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<CreateArPaymentRequest>,
) -> ApiResult {
    let tenant_id = Access::ArManage.require(&session, &ctx).await?;
    let new = body.into_domain()?;

    let key = IdempotencyKey::from_headers(&headers, "ar-payments", &tenant_id.to_string())?;
    if let Some(key) = &key {
        if let Some(id) = key.recall(&ctx).await? {
            if let Some(id) = ids(ids::AR_PAYMENT).parse(&id) {
                if let Some(found) = Model::find_for_tenant(&ctx.db, tenant_id, id).await? {
                    if found.status == Status::Posted.as_str() {
                        return respond(&ctx, StatusCode::CREATED, found).await;
                    }
                    if let Some(result) = Model::resume(&ctx, tenant_id, id).await? {
                        return respond(&ctx, StatusCode::CREATED, result?).await;
                    }
                }
            }
        }
    }

    let checked = new.check(&ctx, tenant_id).await??;
    let (payment, attempt) = Model::begin(&ctx.db, tenant_id, checked).await?;
    if let Some(key) = &key {
        key.remember(&ctx, &ids(ids::AR_PAYMENT).encode(&payment.id))
            .await?;
    }
    let payment = Model::settle(&ctx, tenant_id, payment, attempt).await??;
    respond(&ctx, StatusCode::CREATED, payment).await
}
