use loco_rs::{app::AppContext, prelude::*};
use sea_orm::{prelude::Decimal, ActiveValue, DatabaseTransaction, SqlErr, TransactionTrait};
use zerpto_core::http::problem::Problem;
use zerpto_proto::accounting::v1::ControlAccountRole;

use super::{
    ActiveModel, Applied, Column, DownPaymentOutcome, DownPaymentPlan, DownPaymentRequest, Entity,
    Model, PlannedShare, Status,
};
use crate::{
    grpc::peers,
    models::{
        ap_payment_allocations::{self, AllocationStatus, Cause},
        ap_payments::{self, Status as PaymentStatus},
        ledger::{
            self, payable_advance_roles, Attempt, Claim, JournalLine, LedgerCall, Operation,
            Pending, PostCall, Source, Table,
        },
    },
};

impl Model {
    /// Applies the unapplied down payments of the bill's vendor against its
    /// purchase orders, oldest payment first, up to `amount`: one new
    /// allocation per payment, each booked by its own `AP_PAYMENT_ALLOCATION`
    /// entry on `date`, and one `vendor_payment.allocated` (cause
    /// `down_payment`) per payment. All or nothing. Ported from the
    /// monolith's `ap_payments::apply_down_payments`.
    ///
    /// A bill is applied once: a repeat answers the first result with
    /// `replayed`, and a repeat of an unfinished one finishes it.
    ///
    /// # Errors
    ///
    /// `503` when a peer cannot answer or another call on the same bill is
    /// running: the caller repeats the same request.
    pub async fn apply(
        ctx: &AppContext,
        request: &DownPaymentRequest,
    ) -> Result<DownPaymentOutcome, Problem> {
        // Twice at most: a concurrent first call may insert the row between
        // the lookup and the insert.
        for _ in 0..2 {
            if let Some(outcome) = Self::recall(ctx, request).await? {
                return Ok(outcome);
            }
            if let Some(outcome) = Self::apply_new(ctx, request).await? {
                return Ok(outcome);
            }
        }
        Err(busy())
    }

    /// The answer for a bill already seen: stored, or finished now.
    async fn recall(
        ctx: &AppContext,
        request: &DownPaymentRequest,
    ) -> Result<Option<DownPaymentOutcome>, Problem> {
        let Some(found) = Entity::find()
            .filter(Column::TenantId.eq(request.tenant_id))
            .filter(Column::ApInvoiceId.eq(request.ap_invoice_id))
            .one(&ctx.db)
            .await?
        else {
            return Ok(None);
        };
        if let Some(applied) = found.applied()? {
            return Ok(Some(DownPaymentOutcome::Applied(Applied {
                replayed: true,
                ..applied
            })));
        }
        match ledger::claim(
            &ctx.db,
            Table::DownPaymentApplications,
            request.tenant_id,
            found.id,
        )
        .await?
        {
            Claim::Held => Err(busy()),
            Claim::Free => Ok(Self::find_by_id_for(ctx, found.id)
                .await?
                .and_then(|row| row.applied().ok().flatten())
                .map(|applied| {
                    DownPaymentOutcome::Applied(Applied {
                        replayed: true,
                        ..applied
                    })
                })),
            Claim::Claimed(attempt) => {
                let Some(row) = Self::find_by_id_for(ctx, found.id).await? else {
                    return Ok(None);
                };
                Self::settle(ctx, row, attempt).await.map(Some)
            }
        }
    }

    async fn find_by_id_for(ctx: &AppContext, id: Uuid) -> ModelResult<Option<Self>> {
        Ok(Entity::find_by_id(id).one(&ctx.db).await?)
    }

    /// The stored answer of an applied row.
    pub(super) fn applied(&self) -> ModelResult<Option<Applied>> {
        if self.status != Status::Applied.as_str() {
            return Ok(None);
        }
        let Some(response) = &self.response else {
            return Ok(None);
        };
        serde_json::from_value(response.clone())
            .map(Some)
            .map_err(ModelError::wrap)
    }

    /// The first call for a bill. `None` when another call recorded it
    /// meanwhile.
    async fn apply_new(
        ctx: &AppContext,
        request: &DownPaymentRequest,
    ) -> Result<Option<DownPaymentOutcome>, Problem> {
        let tenant = peers::tenant(ctx, request.tenant_id).await?;
        if request.currency != tenant.base_currency {
            return Ok(Some(DownPaymentOutcome::CurrencyMismatch));
        }
        let lines_for = if request.purchase_order_ids.is_empty() {
            None
        } else {
            match Self::posting_accounts(ctx, request).await? {
                Ok(accounts) => Some(accounts),
                Err(outcome) => return Ok(Some(outcome)),
            }
        };

        let txn = ctx.db.begin().await?;
        let shares = match lines_for {
            Some(_) => Self::take_shares(&txn, request).await?,
            None => Vec::new(),
        };
        let attempt = Attempt::new();
        let mut row = ActiveModel {
            tenant_id: ActiveValue::set(request.tenant_id),
            ap_invoice_id: ActiveValue::set(request.ap_invoice_id),
            vendor_id: ActiveValue::set(request.vendor_id),
            ..Default::default()
        };
        let answer = if shares.is_empty() {
            let applied = Applied {
                applied_amount: Decimal::ZERO,
                allocations: Vec::new(),
                replayed: false,
            };
            let stored = serde_json::to_value(&applied).map_err(ModelError::wrap)?;
            row.status = ActiveValue::set(Status::Applied.as_str().to_string());
            row.request = ActiveValue::set(serde_json::json!({}));
            row.response = ActiveValue::set(Some(stored));
            row.pending_attempt = ActiveValue::set(None);
            row.pending_claimed_until = ActiveValue::set(None);
            Some(applied)
        } else {
            let (payable, advance) = lines_for.unwrap_or_default();
            let plan = DownPaymentPlan {
                pending: Pending {
                    operation: Operation::Allocate,
                    date: request.date,
                    allocation_ids: shares.iter().map(|s| s.allocation_id).collect(),
                    calls: shares
                        .iter()
                        .map(|share| {
                            LedgerCall::Post(PostCall {
                                source: Source::ApPaymentAllocation,
                                source_id: share.allocation_id,
                                date: request.date,
                                description: "Down payment applied to bill".to_string(),
                                currency: request.currency.clone(),
                                lines: vec![
                                    JournalLine::debit(payable, share.amount),
                                    JournalLine::credit(advance, share.amount),
                                ],
                            })
                        })
                        .collect(),
                    accounts: payable_advance_roles(payable, advance),
                },
                shares,
            };
            row.status = ActiveValue::set(Status::Pending.as_str().to_string());
            row.request = ActiveValue::set(serde_json::to_value(&plan).map_err(ModelError::wrap)?);
            row.response = ActiveValue::set(None);
            row.pending_attempt = ActiveValue::set(Some(attempt.token));
            row.pending_claimed_until = ActiveValue::set(Some(Attempt::expiry()));
            None
        };
        let inserted = match row.insert(&txn).await {
            Ok(inserted) => inserted,
            Err(err) if matches!(err.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => {
                // Another call recorded the bill first; the rollback undoes
                // the shares taken here.
                return Ok(None);
            }
            Err(err) => return Err(err.into()),
        };
        txn.commit().await?;
        if let Some(applied) = answer {
            return Ok(Some(DownPaymentOutcome::Applied(applied)));
        }
        Self::settle(ctx, inserted, attempt).await.map(Some)
    }

    /// The Accounts Payable and Vendor Advances accounts the allocations are
    /// booked on, in that order, or why they cannot be booked: an account is
    /// missing, or the period of the date is closed.
    async fn posting_accounts(
        ctx: &AppContext,
        request: &DownPaymentRequest,
    ) -> Result<Result<(Uuid, Uuid), DownPaymentOutcome>, Problem> {
        let control = peers::control_accounts(
            ctx,
            request.tenant_id,
            &[
                ControlAccountRole::AccountsPayable,
                ControlAccountRole::VendorAdvances,
            ],
        )
        .await?;
        let Some(payable) = control.get(ControlAccountRole::AccountsPayable) else {
            return Ok(Err(DownPaymentOutcome::PayableAccountMissing));
        };
        let Some(advance) = control.get(ControlAccountRole::VendorAdvances) else {
            return Ok(Err(DownPaymentOutcome::AdvanceAccountMissing));
        };
        if peers::period_closed(ctx, request.tenant_id, request.date).await? {
            return Ok(Err(DownPaymentOutcome::PeriodClosed));
        }
        Ok(Ok((payable, advance)))
    }

    /// Locks the vendor's posted down payments against the orders (oldest
    /// first, none with a change pending) and writes one pending allocation
    /// per payment that has a balance, up to `amount`.
    async fn take_shares(
        txn: &DatabaseTransaction,
        request: &DownPaymentRequest,
    ) -> ModelResult<Vec<PlannedShare>> {
        let candidates = ap_payments::Entity::find()
            .filter(ap_payments::Column::TenantId.eq(request.tenant_id))
            .filter(ap_payments::Column::VendorId.eq(request.vendor_id))
            .filter(ap_payments::Column::PurchaseOrderId.is_in(request.purchase_order_ids.clone()))
            .filter(ap_payments::Column::Status.eq(PaymentStatus::Posted.as_str()))
            .filter(ap_payments::Column::PendingRequest.is_null())
            .order_by_asc(ap_payments::Column::Id)
            .lock_exclusive()
            .all(txn)
            .await?;
        let mut owed = request.amount;
        let mut shares = Vec::new();
        for payment in candidates {
            if owed <= Decimal::ZERO {
                break;
            }
            let amount = payment.unallocated(txn).await?.min(owed);
            if amount <= Decimal::ZERO {
                continue;
            }
            let row = ap_payment_allocations::ActiveModel {
                ap_payment_id: ActiveValue::set(payment.id),
                ap_invoice_id: ActiveValue::set(request.ap_invoice_id),
                amount: ActiveValue::set(amount),
                allocated_on: ActiveValue::set(request.date),
                status: ActiveValue::set(AllocationStatus::Pending.as_str().to_string()),
                cause: ActiveValue::set(Cause::DownPayment.as_str().to_string()),
                journal_entry_id: ActiveValue::set(None),
                ..Default::default()
            }
            .insert(txn)
            .await?;
            shares.push(PlannedShare {
                allocation_id: row.id,
                ap_payment_id: payment.id,
                amount,
            });
            owed -= amount;
        }
        Ok(shares)
    }
}

fn busy() -> Problem {
    Problem::service_unavailable(
        "down_payments_busy",
        "Down payments are being applied to this bill. Try again shortly.",
    )
}
