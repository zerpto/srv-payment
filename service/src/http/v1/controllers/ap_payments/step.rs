use axum::http::{HeaderMap, StatusCode};
use loco_rs::app::AppContext;
use zerpto_core::http::{
    idempotency::IdempotencyKey,
    problem::{ApiResult, Problem},
    session::CurrentSession,
};

use super::{find::find, respond::respond};
use crate::{
    http::{
        ids::{self, ids},
        v1::controllers::Access,
    },
    models::{
        ap_payments::{Model, PaymentError},
        NewAllocation,
    },
};

/// A change of state of a vendor payment.
#[derive(Debug, Clone)]
pub(super) enum Step {
    Confirm,
    Cancel,
    Void,
    Allocate(Vec<NewAllocation>),
}

impl Step {
    const fn scope(&self) -> &'static str {
        match self {
            Self::Confirm => "ap-payment-confirm",
            Self::Cancel => "ap-payment-cancel",
            Self::Void => "ap-payment-void",
            Self::Allocate(_) => "ap-payment-allocate",
        }
    }
}

/// Runs `step` on the payment the path names. With an `Idempotency-Key`
/// already used for this step of this payment, answers the payment as it is
/// (the monolith's behaviour).
pub(super) async fn run(
    ctx: &AppContext,
    session: &CurrentSession,
    headers: &HeaderMap,
    id: &str,
    step: Step,
) -> ApiResult {
    let tenant_id = Access::ApManage.require(session, ctx).await?;
    let payment = find(ctx, tenant_id, id).await?;
    let key = IdempotencyKey::from_headers(
        headers,
        &format!("{}:{}", step.scope(), payment.id),
        &tenant_id.to_string(),
    )?;
    if let Some(key) = &key {
        if key.recall(ctx).await?.is_some() {
            return respond(ctx, StatusCode::OK, payment).await;
        }
    }
    let done: Result<Model, PaymentError> = match step {
        Step::Confirm => Model::confirm(ctx, tenant_id, payment.id).await?,
        Step::Cancel => Model::cancel(&ctx.db, tenant_id, payment.id)
            .await
            .map_err(Problem::from)?,
        Step::Void => Model::void(ctx, tenant_id, payment.id).await?,
        Step::Allocate(allocations) => {
            Model::allocate(ctx, tenant_id, payment.id, &allocations).await?
        }
    };
    let done = done?;
    if let Some(key) = &key {
        key.remember(ctx, &ids(ids::AP_PAYMENT).encode(&done.id))
            .await?;
    }
    respond(ctx, StatusCode::OK, done).await
}
