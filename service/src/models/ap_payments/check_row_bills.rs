use loco_rs::app::AppContext;
use zerpto_core::http::problem::Problem;

use super::{Model, PaymentError};
use crate::{grpc::peers, models::ap_payment_allocations};

/// Why a bill cannot take its row of `payment`, if one cannot.
///
/// Asks invoicing for the bills the `rows` pay. A bill is refused when it is
/// unknown, another vendor's, not posted, in another currency, or owed less
/// than the row.
///
/// # Errors
///
/// `503` when invoicing cannot answer.
pub(super) async fn check_row_bills(
    ctx: &AppContext,
    payment: &Model,
    rows: &[ap_payment_allocations::Model],
) -> Result<Option<PaymentError>, Problem> {
    let ids: Vec<uuid::Uuid> = rows.iter().map(|row| row.ap_invoice_id).collect();
    let bills = peers::vendor_bills(ctx, payment.tenant_id, &ids).await?;
    for row in rows {
        let Some(bill) = bills.get(&row.ap_invoice_id) else {
            return Ok(Some(PaymentError::UnknownInvoice));
        };
        if bill.party_id != payment.vendor_id {
            return Ok(Some(PaymentError::VendorMismatch));
        }
        if !bill.payable {
            return Ok(Some(PaymentError::InvoiceNotPosted));
        }
        if bill.currency != payment.currency {
            return Ok(Some(PaymentError::CurrencyMismatch));
        }
        if row.amount > bill.amount_due {
            return Ok(Some(PaymentError::ExceedsAmountDue));
        }
    }
    Ok(None)
}
