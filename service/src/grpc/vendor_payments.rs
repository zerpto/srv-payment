//! `zerpto.payment.v1.VendorPayments`: what other services (invoicing) ask
//! payment to do with vendor payments.

use std::collections::HashSet;

use chrono::NaiveDate;
use loco_rs::app::AppContext;
use sea_orm::prelude::Decimal;
use tonic::{Request, Response, Status};
use uuid::Uuid;
use zerpto_core::helpers::{format_amount, parse_amount};
use zerpto_proto::payment::v1::{
    vendor_payments_server::VendorPayments, ApplyDownPaymentsRequest, ApplyDownPaymentsResponse,
    DownPaymentAllocation, DownPaymentOutcome as ProtoOutcome,
};

use crate::models::down_payment_applications::{
    DownPaymentOutcome, DownPaymentRequest, Model as Application,
};

/// The most purchase orders one request may name.
const MAX_ORDERS: usize = 100;

/// The `VendorPayments` gRPC service.
///
/// A refused request is an outcome in the response; a gRPC status means the
/// request was malformed
/// (`INVALID_ARGUMENT`) or the outcome is unknown (`UNAVAILABLE`, repeat the
/// same request).
pub struct VendorPaymentsService {
    ctx: AppContext,
}

impl VendorPaymentsService {
    #[must_use]
    pub const fn new(ctx: AppContext) -> Self {
        Self { ctx }
    }
}

fn uuid(value: &str, field: &str) -> Result<Uuid, Status> {
    Uuid::parse_str(value)
        .ok()
        .filter(|id| !id.is_nil() && id.to_string() == value)
        .ok_or_else(|| Status::invalid_argument(format!("`{field}` must be a lowercase UUID.")))
}

/// Checks the shape of a request.
///
/// # Errors
///
/// `INVALID_ARGUMENT` naming the field at fault.
fn parse(request: ApplyDownPaymentsRequest) -> Result<DownPaymentRequest, Status> {
    let tenant_id = uuid(&request.tenant_id, "tenant_id")?;
    let ap_invoice_id = uuid(&request.ap_invoice_id, "ap_invoice_id")?;
    let vendor_id = uuid(&request.vendor_id, "vendor_id")?;
    if request.purchase_order_ids.len() > MAX_ORDERS {
        return Err(Status::invalid_argument(
            "`purchase_order_ids` takes at most 100 ids.",
        ));
    }
    let mut purchase_order_ids = Vec::with_capacity(request.purchase_order_ids.len());
    let mut seen = HashSet::new();
    for id in &request.purchase_order_ids {
        let id = uuid(id, "purchase_order_ids")?;
        if !seen.insert(id) {
            return Err(Status::invalid_argument(
                "`purchase_order_ids` must not repeat an id.",
            ));
        }
        purchase_order_ids.push(id);
    }
    let amount = parse_amount(&request.amount)
        .filter(|amount| *amount > Decimal::ZERO)
        .ok_or_else(|| {
            Status::invalid_argument("`amount` must be a decimal above zero with two decimals.")
        })?;
    let currency = request.currency;
    if currency.len() != 3 || !currency.chars().all(|c| c.is_ascii_uppercase()) {
        return Err(Status::invalid_argument(
            "`currency` must be an upper case ISO 4217 code.",
        ));
    }
    let date = NaiveDate::parse_from_str(&request.date, "%Y-%m-%d")
        .map_err(|_| Status::invalid_argument("`date` must be a date written YYYY-MM-DD."))?;
    Ok(DownPaymentRequest {
        tenant_id,
        ap_invoice_id,
        vendor_id,
        purchase_order_ids,
        amount,
        currency,
        date,
    })
}

fn refused(outcome: ProtoOutcome) -> ApplyDownPaymentsResponse {
    ApplyDownPaymentsResponse {
        outcome: outcome.into(),
        applied_amount: format_amount(&Decimal::ZERO),
        allocations: Vec::new(),
        replayed: false,
    }
}

#[tonic::async_trait]
impl VendorPayments for VendorPaymentsService {
    async fn apply_down_payments(
        &self,
        request: Request<ApplyDownPaymentsRequest>,
    ) -> Result<Response<ApplyDownPaymentsResponse>, Status> {
        let request = parse(request.into_inner())?;
        let outcome = Application::apply(&self.ctx, &request)
            .await
            .map_err(|problem| {
                tracing::warn!(?problem, "apply_down_payments could not finish");
                Status::unavailable("Down payments could not be applied now. Repeat the request.")
            })?;
        Ok(Response::new(match outcome {
            DownPaymentOutcome::Applied(applied) => ApplyDownPaymentsResponse {
                outcome: ProtoOutcome::Applied.into(),
                applied_amount: format_amount(&applied.applied_amount),
                allocations: applied
                    .allocations
                    .iter()
                    .map(|allocation| DownPaymentAllocation {
                        ap_payment_id: allocation.ap_payment_id.to_string(),
                        amount: format_amount(&allocation.amount),
                        journal_entry_id: allocation.journal_entry_id.to_string(),
                    })
                    .collect(),
                replayed: applied.replayed,
            },
            DownPaymentOutcome::PeriodClosed => refused(ProtoOutcome::PeriodClosed),
            DownPaymentOutcome::PayableAccountMissing => {
                refused(ProtoOutcome::PayableAccountMissing)
            }
            DownPaymentOutcome::AdvanceAccountMissing => {
                refused(ProtoOutcome::AdvanceAccountMissing)
            }
            DownPaymentOutcome::CurrencyMismatch => refused(ProtoOutcome::CurrencyMismatch),
        }))
    }
}
