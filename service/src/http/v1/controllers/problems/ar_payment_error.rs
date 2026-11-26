use zerpto_core::http::problem::Problem;

use crate::models::ar_payments::PaymentError;

impl From<PaymentError> for Problem {
    fn from(err: PaymentError) -> Self {
        match err {
            PaymentError::UnknownCustomer => {
                Self::unprocessable("unknown_customer", "This customer does not exist.")
                    .field("customer_id")
            }
            PaymentError::UnknownCashAccount => Self::unprocessable(
                "unknown_cash_account",
                "The cash account must be active, with a ledger account that accepts postings.",
            )
            .field("cash_account_id"),
            PaymentError::UnknownInvoice => Self::unprocessable(
                "unknown_invoice",
                "An invoice does not exist or belongs to another customer.",
            )
            .field("allocations"),
            PaymentError::InvoiceNotPayable => Self::unprocessable(
                "invoice_not_payable",
                "Only a posted invoice that is not paid yet takes payments.",
            )
            .field("allocations"),
            PaymentError::AllocationsExceedAmount => Self::unprocessable(
                "allocation_exceeds_amount",
                "The allocations add up to more than the payment.",
            )
            .field("allocations"),
            PaymentError::ExceedsAmountDue => Self::unprocessable(
                "allocation_exceeds_amount_due",
                "An allocation is more than the invoice still owes.",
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
            )
            .field("payment_date"),
            PaymentError::ReceivableAccountMissing => Self::unprocessable(
                "receivable_account_missing",
                "The chart of accounts has no active Accounts Receivable account that accepts postings.",
            ),
            PaymentError::UnearnedAccountMissing => Self::unprocessable(
                "unearned_account_missing",
                "The chart of accounts has no active Unearned Revenue account that accepts postings.",
            ),
            PaymentError::Busy => Self::conflict(
                "payment_busy",
                "This payment is being recorded. Try again shortly.",
            ),
        }
    }
}
