use std::collections::HashMap;

use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{ActiveValue, DatabaseTransaction, TransactionTrait};
use zerpto_core::events::outbox;

use super::{events::EventAllocation, Model, PaymentError, Status};
use crate::models::{
    ap_payment_allocations::{self, AllocationStatus},
    ledger::{Answer, Attempt, Operation, Pending},
};

impl Model {
    /// Records what accounting booked for the pending change `attempt`
    /// holds, and puts its event in the outbox, in one transaction.
    ///
    /// # Errors
    ///
    /// When a query fails, or the answers do not fit the plan.
    /// `Ok(Err(Busy))` when another request took the change over meanwhile.
    pub(super) async fn finish(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        id: Uuid,
        attempt: Attempt,
        plan: &Pending,
        answers: &[Answer],
    ) -> ModelResult<Result<Self, PaymentError>> {
        let txn = db.begin().await?;
        let payment = Self::lock(&txn, tenant_id, id).await?;
        if payment.pending_request.is_none() {
            return Ok(Ok(payment));
        }
        if payment.pending_attempt != Some(attempt.token) {
            return Ok(Err(PaymentError::Busy));
        }
        let rows = plan_rows(&txn, plan).await?;
        let wanted = match plan.operation {
            Operation::Confirm | Operation::Void => rows.len() + 1,
            _ => rows.len(),
        };
        if answers.len() != wanted {
            return Err(ModelError::msg(
                "accounting answered a different number of calls",
            ));
        }
        let payment = match plan.operation {
            Operation::Confirm => finish_confirm(&txn, payment, rows, answers).await?,
            Operation::Allocate => finish_allocate(&txn, payment, rows, answers, plan).await?,
            Operation::RemoveAllocation => {
                finish_remove(&txn, payment, rows, answers, plan).await?
            }
            Operation::Void => finish_void(&txn, payment, rows, answers, plan).await?,
            Operation::Record => {
                return Err(ModelError::msg("a vendor payment holds a customer plan"))
            }
        };
        txn.commit().await?;
        Ok(Ok(payment))
    }
}

/// The allocation rows of a plan, in call order.
async fn plan_rows(
    txn: &DatabaseTransaction,
    plan: &Pending,
) -> ModelResult<Vec<ap_payment_allocations::Model>> {
    let mut found: HashMap<Uuid, ap_payment_allocations::Model> =
        ap_payment_allocations::Entity::find()
            .filter(ap_payment_allocations::Column::Id.is_in(plan.allocation_ids.clone()))
            .all(txn)
            .await?
            .into_iter()
            .map(|row| (row.id, row))
            .collect();
    plan.allocation_ids
        .iter()
        .map(|id| {
            found
                .remove(id)
                .ok_or_else(|| ModelError::msg("an allocation of a pending change is gone"))
        })
        .collect()
}

/// Marks `rows` booked with the entry of each answer.
async fn book(
    txn: &DatabaseTransaction,
    rows: Vec<ap_payment_allocations::Model>,
    answers: &[Answer],
) -> ModelResult<Vec<ap_payment_allocations::Model>> {
    let mut booked = Vec::with_capacity(rows.len());
    for (row, answer) in rows.into_iter().zip(answers) {
        let mut active = row.into_active_model();
        active.status = ActiveValue::set(AllocationStatus::Booked.as_str().to_string());
        active.journal_entry_id = ActiveValue::set(Some(answer.journal_entry_id()));
        active.updated_at = ActiveValue::set(Utc::now().into());
        booked.push(active.update(txn).await?);
    }
    Ok(booked)
}

/// Clears the pending change of a payment, with `row`'s other changes.
async fn release_plan(
    txn: &DatabaseTransaction,
    mut row: super::ActiveModel,
) -> ModelResult<Model> {
    row.pending_request = ActiveValue::set(None);
    row.pending_attempt = ActiveValue::set(None);
    row.pending_claimed_until = ActiveValue::set(None);
    Ok(row.update(txn).await?)
}

fn untouched(rows: &[ap_payment_allocations::Model]) -> Vec<EventAllocation<'_>> {
    rows.iter()
        .map(|row| EventAllocation {
            row,
            reversal_journal_entry_id: None,
        })
        .collect()
}

fn reversed<'a>(
    rows: &'a [ap_payment_allocations::Model],
    answers: &[Answer],
) -> Vec<EventAllocation<'a>> {
    rows.iter()
        .zip(answers)
        .map(|(row, answer)| EventAllocation {
            row,
            reversal_journal_entry_id: answer.reversal_entry_id(),
        })
        .collect()
}

async fn finish_confirm(
    txn: &DatabaseTransaction,
    payment: Model,
    rows: Vec<ap_payment_allocations::Model>,
    answers: &[Answer],
) -> ModelResult<Model> {
    let (own, allocations) = answers
        .split_last()
        .ok_or_else(|| ModelError::msg("no answer for the payment"))?;
    let booked = book(txn, rows, allocations).await?;
    let mut row = payment.into_active_model();
    row.status = ActiveValue::set(Status::Posted.as_str().to_string());
    row.journal_entry_id = ActiveValue::set(Some(own.journal_entry_id()));
    let payment = release_plan(txn, row).await?;
    let (subject, event) = payment.posted_event(&untouched(&booked));
    outbox::Model::enqueue(txn, &subject, &event).await?;
    Ok(payment)
}

async fn finish_allocate(
    txn: &DatabaseTransaction,
    payment: Model,
    rows: Vec<ap_payment_allocations::Model>,
    answers: &[Answer],
    plan: &Pending,
) -> ModelResult<Model> {
    let booked = book(txn, rows, answers).await?;
    let payment = release_plan(txn, payment.into_active_model()).await?;
    let cause = booked
        .first()
        .map_or("manual", |row| row.cause.as_str())
        .to_string();
    let unallocated = payment.unallocated(txn).await?;
    let (subject, event) =
        payment.allocated_event(&cause, plan.date, &untouched(&booked), unallocated);
    outbox::Model::enqueue(txn, &subject, &event).await?;
    Ok(payment)
}

async fn finish_remove(
    txn: &DatabaseTransaction,
    payment: Model,
    rows: Vec<ap_payment_allocations::Model>,
    answers: &[Answer],
    plan: &Pending,
) -> ModelResult<Model> {
    ap_payment_allocations::Entity::delete_many()
        .filter(ap_payment_allocations::Column::Id.is_in(plan.allocation_ids.clone()))
        .exec(txn)
        .await?;
    let payment = release_plan(txn, payment.into_active_model()).await?;
    let unallocated = payment.unallocated(txn).await?;
    let (subject, event) = payment.removed_event(plan.date, &reversed(&rows, answers), unallocated);
    outbox::Model::enqueue(txn, &subject, &event).await?;
    Ok(payment)
}

async fn finish_void(
    txn: &DatabaseTransaction,
    payment: Model,
    rows: Vec<ap_payment_allocations::Model>,
    answers: &[Answer],
    plan: &Pending,
) -> ModelResult<Model> {
    let (own, allocations) = answers
        .split_last()
        .ok_or_else(|| ModelError::msg("no answer for the payment"))?;
    let reversal = own
        .reversal_entry_id()
        .ok_or_else(|| ModelError::msg("the payment's entry was not reversed"))?;
    ap_payment_allocations::Entity::delete_many()
        .filter(ap_payment_allocations::Column::Id.is_in(plan.allocation_ids.clone()))
        .exec(txn)
        .await?;
    let mut row = payment.into_active_model();
    row.status = ActiveValue::set(Status::Void.as_str().to_string());
    row.voided_on = ActiveValue::set(Some(plan.date));
    row.reversal_journal_entry_id = ActiveValue::set(Some(reversal));
    let payment = release_plan(txn, row).await?;
    let (subject, event) = payment.voided_event(&reversed(&rows, allocations));
    outbox::Model::enqueue(txn, &subject, &event).await?;
    Ok(payment)
}
