use axum::http::HeaderMap;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::step::{run, Step};

/// `POST /v1/ap/payments/{id}/void` (`voidApPayment`): reverse a posted payment.
///
/// # Errors
///
/// `403` without the permission to manage vendor payments, `404` for an unknown
/// payment, `409` when it is not posted or is busy, `422` when accounting
/// refuses the reversal, `503` when a peer (IAM, accounting) cannot answer.
#[debug_handler]
pub async fn void(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    run(&ctx, &session, &headers, &id, Step::Void).await
}
