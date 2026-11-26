use axum::http::HeaderMap;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::step::{run, Step};

/// `POST /v1/ap/payments/{id}/confirm` (`postApPayment`): post a draft: book its entries through accounting.
#[debug_handler]
pub async fn confirm(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    run(&ctx, &session, &headers, &id, Step::Confirm).await
}
