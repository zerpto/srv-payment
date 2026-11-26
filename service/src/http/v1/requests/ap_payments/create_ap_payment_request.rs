use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::{helpers::non_blank, http::problem::Problem};

use super::{
    super::{fields, AllocationRequest},
    PaymentSourceRequest,
};
use crate::{
    http::ids,
    models::ap_payments::{Funding, NewPayment, PaymentError, DEFAULT_METHOD, METHODS},
};

/// `POST /v1/ap/payments` (`ApPaymentInput`).
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateApPaymentRequest {
    pub vendor_id: String,
    pub payment_date: String,
    pub currency: String,
    pub amount: String,
    /// `bank_transfer` (the default for a cash account), `cash` or `other`;
    /// ignored for a credit card.
    #[serde(default)]
    pub method: Option<String>,
    #[serde(default)]
    pub reference: Option<String>,
    pub paid_via: PaymentSourceRequest,
    #[serde(default)]
    pub purchase_order_id: Option<String>,
    #[serde(default)]
    pub allocations: Option<Vec<AllocationRequest>>,
}

/// `400 invalid_method` unless `method` is one of the AP methods.
pub(super) fn method(method: Option<String>) -> Result<Option<String>, Problem> {
    match non_blank(method) {
        None => Ok(None),
        Some(method) if METHODS.contains(&method.as_str()) => Ok(Some(method)),
        Some(_) => Err(Problem::bad_request(
            "invalid_method",
            "`method` must be `bank_transfer`, `cash` or `other`.",
        )
        .field("method")),
    }
}

/// The method stored for `funding`: none for a card, the default for cash.
pub(super) fn method_for(funding: Funding, method: Option<String>) -> Option<String> {
    match funding {
        Funding::CreditCard(_) => None,
        Funding::CashAccount(_) => Some(method.unwrap_or_else(|| DEFAULT_METHOD.to_string())),
    }
}

impl CreateApPaymentRequest {
    /// The checked body as the model takes it.
    ///
    /// # Errors
    ///
    /// `400` for a malformed amount, date, currency or method, `422` for a
    /// malformed allocation, `paid_via`, or an id of the wrong kind.
    pub fn into_domain(self) -> Result<NewPayment, Problem> {
        let amount = fields::amount(&self.amount)?;
        let method = method(self.method)?;
        let funding = self.paid_via.into_domain()?;
        Ok(NewPayment {
            vendor_id: fields::reference(&self.vendor_id, ids::VENDOR, || {
                PaymentError::UnknownVendor.into()
            })?,
            payment_date: fields::payment_date(&self.payment_date)?,
            currency: fields::currency(&self.currency)?,
            amount,
            method: method_for(funding, method),
            reference: non_blank(self.reference),
            funding,
            purchase_order_id: non_blank(self.purchase_order_id)
                .map(|id| {
                    fields::reference(&id, ids::PURCHASE_ORDER, || {
                        PaymentError::UnknownPurchaseOrder.into()
                    })
                })
                .transpose()?,
            allocations: fields::allocations(
                self.allocations.unwrap_or_default(),
                ids::AP_INVOICE,
                || PaymentError::UnknownInvoice.into(),
            )?,
        })
    }
}
