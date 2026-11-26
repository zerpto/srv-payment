use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::helpers::format_amount;

use super::{PaymentAllocation, PaymentSource};
use crate::{
    http::ids::{self, ids},
    models::ap_payments::Detail,
};

/// A vendor payment (`ApPayment`).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct ApPayment {
    pub id: String,
    pub vendor_id: String,
    pub payment_date: NaiveDate,
    /// `draft`, `posted`, `cancelled` or `void`.
    pub status: String,
    pub currency: String,
    pub amount: String,
    /// Null when charged to a credit card.
    pub method: Option<String>,
    pub reference: Option<String>,
    pub paid_via: PaymentSource,
    /// One per bill: every allocation to it added up.
    pub allocations: Vec<PaymentAllocation>,
    pub purchase_order_id: Option<String>,
    pub unallocated_amount: String,
    pub journal_entry_id: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl From<Detail> for ApPayment {
    fn from(detail: Detail) -> Self {
        let payment = detail.payment;
        Self {
            id: ids(ids::AP_PAYMENT).encode(&payment.id),
            vendor_id: ids(ids::VENDOR).encode(&payment.vendor_id),
            payment_date: payment.payment_date,
            status: payment.status,
            currency: payment.currency,
            amount: format_amount(&payment.amount),
            method: payment.method,
            reference: payment.reference,
            paid_via: PaymentSource {
                cash_account_id: payment
                    .cash_account_id
                    .map(|id| ids(ids::CASH_ACCOUNT).encode(&id)),
                credit_card_id: payment
                    .credit_card_id
                    .map(|id| ids(ids::CREDIT_CARD).encode(&id)),
            },
            allocations: detail
                .allocations
                .iter()
                .map(|share| PaymentAllocation {
                    invoice_id: ids(ids::AP_INVOICE).encode(&share.invoice_id),
                    amount: format_amount(&share.amount),
                })
                .collect(),
            purchase_order_id: payment
                .purchase_order_id
                .map(|id| ids(ids::PURCHASE_ORDER).encode(&id)),
            unallocated_amount: format_amount(&detail.unallocated),
            journal_entry_id: payment
                .journal_entry_id
                .map(|id| ids(ids::JOURNAL_ENTRY).encode(&id)),
            created_at: payment.created_at.with_timezone(&Utc),
        }
    }
}
