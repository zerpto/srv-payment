use axum::http::HeaderMap;
use loco_rs::prelude::*;
use zerpto_core::{
    http::{problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::step::{run, Step};
use crate::http::v1::requests::ap_payments::AllocateRequest;

/// `POST /v1/ap/payments/{id}/allocations` (`allocateApPayment`): apply what
/// is left of a posted payment to more bills.
///
/// # Errors
///
/// `403` without the permission to manage vendor payments, `404` for an unknown
/// payment, `409` when it is not posted or is busy, `422` for invalid input or
/// an allocation it refuses, `503` when a peer (IAM, invoicing, accounting)
/// cannot answer.
#[debug_handler]
pub async fn allocate(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
    ValidatedJson(body): ValidatedJson<AllocateRequest>,
) -> ApiResult {
    let allocations = body.into_domain()?;
    run(&ctx, &session, &headers, &id, Step::Allocate(allocations)).await
}
