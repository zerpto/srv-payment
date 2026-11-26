use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{Model, Settled};
use crate::models::ledger::{self, Claim, Pending, Table};

impl Model {
    /// Finishes a change of the payment left pending (a lost answer or a
    /// crash) by sending its stored calls again, which books nothing new.
    /// Every change to a posted payment, and `payment:resume`, calls it first.
    ///
    /// # Errors
    ///
    /// `503` when accounting cannot answer: the change stays pending.
    pub async fn resume(ctx: &AppContext, tenant_id: Uuid, id: Uuid) -> Result<Settled, Problem> {
        let attempt = match ledger::claim(&ctx.db, Table::ApPayments, tenant_id, id).await? {
            Claim::Free => return Ok(Settled::Nothing),
            Claim::Held => return Ok(Settled::Busy),
            Claim::Claimed(attempt) => attempt,
        };
        let Some(payment) = Self::find_for_tenant(&ctx.db, tenant_id, id).await? else {
            return Ok(Settled::Nothing);
        };
        let Some(stored) = payment.pending_request.as_ref() else {
            return Ok(Settled::Nothing);
        };
        let operation = Pending::from_json(stored)?.operation;
        let result = Self::settle(ctx, tenant_id, payment, attempt)
            .await?
            .map(|_| ());
        Ok(Settled::Finished { operation, result })
    }
}
