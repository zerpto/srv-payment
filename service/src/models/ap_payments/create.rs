use loco_rs::prelude::*;
use sea_orm::{ActiveValue, DatabaseTransaction, TransactionTrait};

use super::{ActiveModel, CheckedDraft, Model, Status};
use crate::models::{
    ap_payment_allocations::{self, AllocationStatus, Cause},
    Share,
};

impl Model {
    /// Writes a checked draft. Nothing is booked and no bill owes less.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn create(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        checked: CheckedDraft,
    ) -> ModelResult<Self> {
        let new = checked.new;
        let txn = db.begin().await?;
        let payment = ActiveModel {
            tenant_id: ActiveValue::set(tenant_id),
            vendor_id: ActiveValue::set(new.vendor_id),
            cash_account_id: ActiveValue::set(new.funding.cash_account_id()),
            credit_card_id: ActiveValue::set(new.funding.credit_card_id()),
            purchase_order_id: ActiveValue::set(new.purchase_order_id),
            payment_date: ActiveValue::set(new.payment_date),
            currency: ActiveValue::set(new.currency),
            amount: ActiveValue::set(new.amount),
            method: ActiveValue::set(new.method),
            reference: ActiveValue::set(new.reference),
            status: ActiveValue::set(Status::Draft.as_str().to_string()),
            journal_entry_id: ActiveValue::set(None),
            reversal_journal_entry_id: ActiveValue::set(None),
            voided_on: ActiveValue::set(None),
            pending_request: ActiveValue::set(None),
            pending_attempt: ActiveValue::set(None),
            pending_claimed_until: ActiveValue::set(None),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        store_drafts(&txn, &payment, &checked.shares).await?;
        txn.commit().await?;
        Ok(payment)
    }
}

/// Writes a draft's allocations, one per bill, dated on the payment.
pub(super) async fn store_drafts(
    txn: &DatabaseTransaction,
    payment: &Model,
    shares: &[Share],
) -> ModelResult<()> {
    for share in shares {
        ap_payment_allocations::ActiveModel {
            ap_payment_id: ActiveValue::set(payment.id),
            ap_invoice_id: ActiveValue::set(share.invoice_id),
            amount: ActiveValue::set(share.amount),
            allocated_on: ActiveValue::set(payment.payment_date),
            status: ActiveValue::set(AllocationStatus::Draft.as_str().to_string()),
            cause: ActiveValue::set(Cause::Posting.as_str().to_string()),
            journal_entry_id: ActiveValue::set(None),
            ..Default::default()
        }
        .insert(txn)
        .await?;
    }
    Ok(())
}
