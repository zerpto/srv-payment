use axum::http::HeaderMap;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::step::{run, Step};

/// `POST /v1/ap/payments/{id}/cancel` (`cancelApPayment`): drop a draft.
///
/// # Errors
///
/// `403` without the permission to manage vendor payments, `404` for an unknown
/// payment, `409` when it is not a draft, `503` when IAM cannot answer.
#[debug_handler]
pub async fn cancel(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    run(&ctx, &session, &headers, &id, Step::Cancel).await
}
