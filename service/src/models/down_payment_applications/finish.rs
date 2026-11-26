use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{ActiveValue, TransactionTrait};
use zerpto_core::{events::outbox, http::problem::Problem};

use super::{
    Applied, AppliedDownPayment, Column, DownPaymentOutcome, DownPaymentPlan, Entity, Model, Status,
};
use crate::{
    grpc::peers::Peer,
    models::{
        ap_payment_allocations::{self, AllocationStatus, Cause},
        ap_payments::{self, events::EventAllocation},
        ledger::{Answer, Attempt},
    },
};

impl Model {
    /// Marks the allocations booked, stores the answer and puts one
    /// `vendor_payment.allocated` per payment in the outbox, in one
    /// transaction.
    pub(super) async fn finish(
        db: &DatabaseConnection,
        id: Uuid,
        attempt: Attempt,
        plan: &DownPaymentPlan,
        answers: &[Answer],
    ) -> Result<DownPaymentOutcome, Problem> {
        if answers.len() != plan.shares.len() {
            return Err(Peer::Accounting.broken("answers do not fit the down payments"));
        }
        let txn = db.begin().await?;
        let row = Entity::find()
            .filter(Column::Id.eq(id))
            .lock_exclusive()
            .one(&txn)
            .await?
            .ok_or(ModelError::EntityNotFound)?;
        if let Some(applied) = row.applied()? {
            return Ok(DownPaymentOutcome::Applied(applied));
        }
        if row.pending_attempt != Some(attempt.token) {
            return Err(Problem::service_unavailable(
                "down_payments_busy",
                "Down payments are being applied to this bill. Try again shortly.",
            ));
        }
        let mut allocations = Vec::with_capacity(plan.shares.len());
        for (share, answer) in plan.shares.iter().zip(answers) {
            let stored = ap_payment_allocations::Entity::find_by_id(share.allocation_id)
                .one(&txn)
                .await?
                .ok_or(ModelError::EntityNotFound)?;
            let mut active = stored.into_active_model();
            active.status = ActiveValue::set(AllocationStatus::Booked.as_str().to_string());
            active.journal_entry_id = ActiveValue::set(Some(answer.journal_entry_id()));
            active.updated_at = ActiveValue::set(Utc::now().into());
            let booked = active.update(&txn).await?;
            let payment = ap_payments::Entity::find_by_id(share.ap_payment_id)
                .one(&txn)
                .await?
                .ok_or(ModelError::EntityNotFound)?;
            let unallocated = payment.unallocated(&txn).await?;
            let (subject, event) = payment.allocated_event(
                Cause::DownPayment.as_str(),
                plan.pending.date,
                &[EventAllocation {
                    row: &booked,
                    reversal_journal_entry_id: None,
                }],
                unallocated,
            );
            outbox::Model::enqueue(&txn, &subject, &event).await?;
            allocations.push(AppliedDownPayment {
                ap_payment_id: share.ap_payment_id,
                amount: share.amount,
                journal_entry_id: answer.journal_entry_id(),
            });
        }
        let applied = Applied {
            applied_amount: plan.shares.iter().map(|share| share.amount).sum(),
            allocations,
            replayed: false,
        };
        let mut active = row.into_active_model();
        active.status = ActiveValue::set(Status::Applied.as_str().to_string());
        active.response = ActiveValue::set(Some(
            serde_json::to_value(&applied).map_err(ModelError::wrap)?,
        ));
        active.pending_attempt = ActiveValue::set(None);
        active.pending_claimed_until = ActiveValue::set(None);
        active.update(&txn).await?;
        txn.commit().await?;
        Ok(DownPaymentOutcome::Applied(applied))
    }
}
