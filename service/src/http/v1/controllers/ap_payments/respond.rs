use axum::http::StatusCode;
use loco_rs::app::AppContext;
use zerpto_core::{
    helpers::json,
    http::{envelope::EmptyMeta, problem::ApiResult},
};

use crate::{http::v1::response::ApPayment, models::ap_payments::Model};

/// One vendor payment with its allocations.
pub(super) async fn respond(ctx: &AppContext, status: StatusCode, payment: Model) -> ApiResult {
    let detail = Model::detail(&ctx.db, payment).await?;
    Ok(json(status, ApPayment::from(detail), EmptyMeta::default()))
}
