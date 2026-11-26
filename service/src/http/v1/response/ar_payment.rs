use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::helpers::format_amount;

use super::PaymentAllocation;
use crate::{
    http::ids::{self, ids},
    models::ar_payments::Detail,
};

/// A customer payment (`ArPayment`).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct ArPayment {
    pub id: String,
    pub customer_id: String,
    pub payment_date: NaiveDate,
    pub currency: String,
    pub amount: String,
    pub method: String,
    pub reference: Option<String>,
    pub cash_account_id: String,
    /// One per invoice.
    pub allocations: Vec<PaymentAllocation>,
    pub journal_entry_id: String,
    pub created_at: DateTime<Utc>,
}

impl From<Detail> for ArPayment {
    fn from(detail: Detail) -> Self {
        let payment = detail.payment;
        Self {
            id: ids(ids::AR_PAYMENT).encode(&payment.id),
            customer_id: ids(ids::CUSTOMER).encode(&payment.customer_id),
            payment_date: payment.payment_date,
            currency: payment.currency,
            amount: format_amount(&payment.amount),
            method: payment.method,
            reference: payment.reference,
            cash_account_id: ids(ids::CASH_ACCOUNT).encode(&payment.cash_account_id),
            allocations: detail
                .allocations
                .iter()
                .map(|allocation| PaymentAllocation {
                    invoice_id: ids(ids::AR_INVOICE).encode(&allocation.ar_invoice_id),
                    amount: format_amount(&allocation.amount),
                })
                .collect(),
            // Only posted payments are shown, and those have one.
            journal_entry_id: payment
                .journal_entry_id
                .map(|id| ids(ids::JOURNAL_ENTRY).encode(&id))
                .unwrap_or_default(),
            created_at: payment.created_at.with_timezone(&Utc),
        }
    }
}
