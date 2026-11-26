use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{Model, PaymentError};
use crate::models::ledger::{self, Claim, Table};

impl Model {
    /// Finishes a payment left in `posting` (a lost answer or a crash): the
    /// same journal call again, which books nothing new. `None` when the
    /// payment is gone (it was refused).
    ///
    /// # Errors
    ///
    /// `503` when a peer cannot answer. `Ok(Some(Err(Busy)))` while another
    /// request holds it.
    pub async fn resume(
        ctx: &AppContext,
        tenant_id: Uuid,
        id: Uuid,
    ) -> Result<Option<Result<Self, PaymentError>>, Problem> {
        match ledger::claim(&ctx.db, Table::ArPayments, tenant_id, id).await? {
            Claim::Held => Ok(Some(Err(PaymentError::Busy))),
            Claim::Free => Ok(Self::find_for_tenant(&ctx.db, tenant_id, id).await?.map(Ok)),
            Claim::Claimed(attempt) => {
                let Some(payment) = Self::find_for_tenant(&ctx.db, tenant_id, id).await? else {
                    return Ok(None);
                };
                Ok(Some(Self::settle(ctx, tenant_id, payment, attempt).await?))
            }
        }
    }
}
