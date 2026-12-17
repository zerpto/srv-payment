use std::collections::HashMap;

use uuid::Uuid;

use super::PaymentError;
use crate::{grpc::peers::PeerInvoice, models::Share};

/// Why `shares` cannot be paid to `vendor_id`, if they cannot.
///
/// A bill is refused when it is unknown, another vendor's, not posted, or owed
/// less than the share.
pub(super) fn check_share_bills(
    vendor_id: Uuid,
    shares: &[Share],
    bills: &HashMap<Uuid, PeerInvoice>,
) -> Option<PaymentError> {
    for share in shares {
        let Some(bill) = bills.get(&share.invoice_id) else {
            return Some(PaymentError::UnknownInvoice);
        };
        if bill.party_id != vendor_id {
            return Some(PaymentError::VendorMismatch);
        }
        if !bill.payable {
            return Some(PaymentError::InvoiceNotPosted);
        }
        if share.amount > bill.amount_due {
            return Some(PaymentError::ExceedsAmountDue);
        }
    }
    None
}
