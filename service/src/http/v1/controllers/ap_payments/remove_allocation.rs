use axum::http::StatusCode;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::find::find;
use crate::{
    http::{
        ids::{self, ids},
        v1::controllers::Access,
    },
    models::ap_payments::{Model, PaymentError},
};

/// `DELETE /v1/ap/payments/{id}/allocations/{invoice_id}`
/// (`removeApPaymentAllocation`): take back every allocation of the payment
/// to that bill. `204` with no body.
///
/// # Errors
///
/// `403` without the permission to manage vendor payments, `404` for an unknown
/// payment or an allocation that is not there, `409` when it is not posted or
/// is busy, `422` when accounting refuses the change, `503` when a peer (IAM,
/// accounting) cannot answer.
#[debug_handler]
pub async fn remove_allocation(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path((id, invoice_id)): Path<(String, String)>,
) -> ApiResult {
    let tenant_id = Access::ApManage.require(&session, &ctx).await?;
    let payment = find(&ctx, tenant_id, &id).await?;
    let Some(bill_id) = ids(ids::AP_INVOICE).parse(&invoice_id) else {
        return Err(PaymentError::AllocationNotFound.into());
    };
    Model::remove_allocation(&ctx, tenant_id, payment.id, bill_id).await??;
    Ok(StatusCode::NO_CONTENT.into_response())
}
