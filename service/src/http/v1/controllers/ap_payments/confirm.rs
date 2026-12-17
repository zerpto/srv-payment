use axum::http::HeaderMap;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::step::{run, Step};

/// `POST /v1/ap/payments/{id}/confirm` (`postApPayment`): post a draft.
///
/// Books its entries through accounting.
///
/// # Errors
///
/// `403` without the permission to manage vendor payments, `404` for an unknown
/// payment, `409` when it is not a draft or is busy, `422` when accounting
/// refuses the entries, `503` when a peer (IAM, accounting) cannot answer.
#[debug_handler]
pub async fn confirm(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    run(&ctx, &session, &headers, &id, Step::Confirm).await
}
