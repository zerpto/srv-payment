use axum::http::StatusCode;
use loco_rs::prelude::*;
use zerpto_core::{
    http::{problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::{find::find, respond::respond};
use crate::{
    http::v1::{controllers::Access, requests::ap_payments::UpdateApPaymentRequest},
    models::ap_payments::{Model, PaymentError, Status},
};

/// `PATCH /v1/ap/payments/{id}` (`updateApPayment`): change a draft. What is
/// not sent stays; `allocations` replaces the whole list.
#[debug_handler]
pub async fn update(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    ValidatedJson(body): ValidatedJson<UpdateApPaymentRequest>,
) -> ApiResult {
    let tenant_id = Access::ApManage.require(&session, &ctx).await?;
    let changes = body.into_domain()?;
    let current = find(&ctx, tenant_id, &id).await?;
    if current.status != Status::Draft.as_str() || current.pending_request.is_some() {
        return Err(PaymentError::NotEditable.into());
    }
    let (payment_id, seen) = (current.id, current.updated_at);
    let detail = Model::detail(&ctx.db, current).await?;
    // The peers are asked before the transaction opens.
    let checked = changes
        .merge(&detail)
        .check_draft(&ctx, tenant_id)
        .await??;
    let payment = Model::apply_changes(&ctx.db, tenant_id, payment_id, seen, checked).await??;
    respond(&ctx, StatusCode::OK, payment).await
}
