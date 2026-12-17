use axum::http::StatusCode;
use loco_rs::prelude::*;
use zerpto_core::http::{
    problem::{ApiResult, Problem},
    session::CurrentSession,
};

use super::respond::respond;
use crate::{
    http::{
        ids::{self, ids},
        v1::controllers::Access,
    },
    models::ar_payments::Model,
};

/// `GET /v1/ar/payments/{id}` (`getArPayment`).
///
/// # Errors
///
/// `403` without the permission to read customer payments, `404` for an unknown payment,
/// `503` when IAM cannot answer.
#[debug_handler]
pub async fn show(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = Access::ArRead.require(&session, &ctx).await?;
    let id = ids(ids::AR_PAYMENT).require(&id)?;
    let payment = Model::find_posted(&ctx.db, tenant_id, id)
        .await?
        .ok_or_else(|| Problem::not_found("No such payment."))?;
    respond(&ctx, StatusCode::OK, payment).await
}
