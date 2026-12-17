use axum::http::StatusCode;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::{find::find, respond::respond};
use crate::http::v1::controllers::Access;

/// `GET /v1/ap/payments/{id}` (`getApPayment`).
///
/// # Errors
///
/// `403` without the permission to read vendor payments, `404` for an unknown payment,
/// `503` when IAM cannot answer.
#[debug_handler]
pub async fn show(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = Access::ApRead.require(&session, &ctx).await?;
    let payment = find(&ctx, tenant_id, &id).await?;
    respond(&ctx, StatusCode::OK, payment).await
}
