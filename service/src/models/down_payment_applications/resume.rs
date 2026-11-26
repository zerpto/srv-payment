use loco_rs::{app::AppContext, prelude::*};
use zerpto_core::http::problem::Problem;

use super::{DownPaymentOutcome, Entity, Model};
use crate::models::ledger::{self, Claim, Table};

impl Model {
    /// Finishes an application left pending (a lost answer or a crash) for
    /// `payment:resume`. `None` when nothing was pending or another request
    /// holds it.
    ///
    /// # Errors
    ///
    /// `503` when accounting cannot answer.
    pub async fn resume(
        ctx: &AppContext,
        tenant_id: Uuid,
        id: Uuid,
    ) -> Result<Option<DownPaymentOutcome>, Problem> {
        let Claim::Claimed(attempt) =
            ledger::claim(&ctx.db, Table::DownPaymentApplications, tenant_id, id).await?
        else {
            return Ok(None);
        };
        let Some(row) = Entity::find_by_id(id).one(&ctx.db).await? else {
            return Ok(None);
        };
        Self::settle(ctx, row, attempt).await.map(Some)
    }
}
