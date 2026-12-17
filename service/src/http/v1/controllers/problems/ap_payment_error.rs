use zerpto_core::http::problem::Problem;

use crate::models::ap_payments::PaymentError;

impl From<PaymentError> for Problem {
    fn from(err: PaymentError) -> Self {
        match err {
            PaymentError::UnknownVendor => {
                Self::unprocessable("unknown_vendor", "This vendor does not exist.")
                    .field("vendor_id")
            }
            PaymentError::UnknownCashAccount => Self::unprocessable(
                "unknown_cash_account",
                "The cash account must be active, with a ledger account that accepts postings.",
            )
            .field("paid_via"),
            PaymentError::UnknownCreditCard => Self::unprocessable(
                "unknown_credit_card",
                "The credit card does not exist, or its ledger account takes no postings.",
            )
            .field("paid_via"),
            PaymentError::CreditCardArchived => Self::unprocessable(
                "credit_card_archived",
                "The credit card is archived and takes no new charges.",
            )
            .field("paid_via"),
            PaymentError::CreditLimitExceeded => Self::unprocessable(
                "credit_limit_exceeded",
                "Posting this payment would put the credit card over its limit.",
            )
            .field("paid_via"),
            PaymentError::UnknownPurchaseOrder => Self::unprocessable(
                "unknown_purchase_order",
                "This purchase order does not exist.",
            )
            .field("purchase_order_id"),
            PaymentError::UnknownInvoice => {
                Self::unprocessable("unknown_invoice", "A bill does not exist.")
                    .field("allocations")
            }
            PaymentError::InvoiceNotPosted
            | PaymentError::NotDraft
            | PaymentError::NotEditable
            | PaymentError::NotCancellable
            | PaymentError::NotVoidable
            | PaymentError::NotPosted
            | PaymentError::Busy => conflict(err),
            PaymentError::VendorMismatch => Self::unprocessable(
                "vendor_mismatch",
                "A bill or the purchase order belongs to another vendor.",
            ),
            PaymentError::AllocationsExceedAmount => Self::unprocessable(
                "allocations_exceed_amount",
                "The allocations add up to more than the payment.",
            )
            .field("allocations"),
            PaymentError::ExceedsUnallocated => Self::unprocessable(
                "exceeds_unallocated",
                "The allocations add up to more than what is left of the payment.",
            )
            .field("allocations"),
            PaymentError::ExceedsAmountDue => Self::unprocessable(
                "exceeds_amount_due",
                "An allocation is more than the bill still owes.",
            )
            .field("allocations"),
            PaymentError::CurrencyMismatch => Self::unprocessable(
                "currency_mismatch",
                "Payments must be in the tenant's base currency.",
            )
            .field("currency"),
            PaymentError::PeriodClosed => Self::unprocessable(
                "period_closed",
                "The period of the date to book is closed.",
            ),
            PaymentError::AllocationNotFound => Self::not_found_with(
                "allocation_not_found",
                "This payment has no allocation on that bill.",
            ),
            PaymentError::PayableAccountMissing => Self::unprocessable(
                "payable_account_missing",
                "The chart of accounts has no active Accounts Payable account that accepts postings.",
            ),
            PaymentError::AdvanceAccountMissing => Self::unprocessable(
                "advance_account_missing",
                "The chart of accounts has no active Vendor Advances account that accepts postings.",
            ),
        }
    }
}

/// The refusals that answer `409`: the payment or a bill is not in the state the
/// change needs. `Busy` is the last arm, so it takes any variant not named.
fn conflict(err: PaymentError) -> Problem {
    match err {
        PaymentError::InvoiceNotPosted => Problem::conflict(
            "invoice_not_posted",
            "Only a posted bill that is not paid yet takes payments.",
        )
        .field("allocations"),
        PaymentError::NotDraft => {
            Problem::conflict("payment_not_draft", "Only a draft payment can be posted.")
        }
        PaymentError::NotEditable => Problem::conflict(
            "payment_not_editable",
            "Only a draft payment can be changed.",
        ),
        PaymentError::NotCancellable => Problem::conflict(
            "payment_not_cancellable",
            "Only a draft payment can be cancelled.",
        ),
        PaymentError::NotVoidable => Problem::conflict(
            "payment_not_voidable",
            "Only a posted payment can be voided.",
        ),
        PaymentError::NotPosted => Problem::conflict(
            "payment_not_posted",
            "Allocations are made on a posted payment.",
        ),
        _ => Problem::conflict(
            "payment_busy",
            "This payment is being changed. Read it and try again shortly.",
        ),
    }
}
