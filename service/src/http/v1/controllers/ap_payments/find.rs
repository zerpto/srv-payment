use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use crate::{
    http::ids::{self, ids},
    models::ap_payments::Model,
};

/// The tenant's vendor payment the path names.
pub(super) async fn find(ctx: &AppContext, tenant_id: Uuid, id: &str) -> Result<Model, Problem> {
    let id = ids(ids::AP_PAYMENT).require(id)?;
    Model::find_for_tenant(&ctx.db, tenant_id, id)
        .await?
        .ok_or_else(|| Problem::not_found("No such payment."))
}
