use loco_rs::prelude::*;
use sea_orm::{ActiveValue, DatabaseTransaction};

use super::Model;
use crate::models::ledger::{Attempt, Pending};

impl Model {
    /// Stores `plan` as the payment's pending change, held by a new attempt.
    /// Call it on a row locked in `txn` that has nothing pending.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub(super) async fn hold(
        self,
        txn: &DatabaseTransaction,
        plan: &Pending,
    ) -> ModelResult<(Self, Attempt)> {
        let attempt = Attempt::new();
        let mut row = self.into_active_model();
        row.pending_request = ActiveValue::set(Some(plan.to_json()?));
        row.pending_attempt = ActiveValue::set(Some(attempt.token));
        row.pending_claimed_until = ActiveValue::set(Some(Attempt::expiry()));
        Ok((row.update(txn).await?, attempt))
    }
}
