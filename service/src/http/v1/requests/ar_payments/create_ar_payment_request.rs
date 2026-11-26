use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::helpers::non_blank;
use zerpto_core::http::problem::Problem;

use super::super::{fields, AllocationRequest};
use crate::{
    http::ids,
    models::ar_payments::{NewPayment, PaymentError, METHODS},
};

/// `POST /v1/ar/payments` (`ArPaymentInput`).
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateArPaymentRequest {
    pub customer_id: String,
    pub payment_date: String,
    pub currency: String,
    pub amount: String,
    /// `bank_transfer` (the default), `cash`, `card` or `other`.
    #[serde(default)]
    pub method: Option<String>,
    #[serde(default)]
    pub reference: Option<String>,
    pub cash_account_id: String,
    pub allocations: Vec<AllocationRequest>,
}

impl CreateArPaymentRequest {
    /// The checked body as the model takes it.
    ///
    /// # Errors
    ///
    /// `400` for a malformed amount, date, currency or method, `422` for a
    /// malformed allocation or an id of the wrong kind.
    pub fn into_domain(self) -> Result<NewPayment, Problem> {
        let amount = fields::amount(&self.amount)?;
        let method = non_blank(self.method).unwrap_or_else(|| METHODS[0].to_string());
        if !METHODS.contains(&method.as_str()) {
            return Err(Problem::bad_request(
                "invalid_method",
                "`method` must be `bank_transfer`, `cash`, `card` or `other`.",
            )
            .field("method"));
        }
        Ok(NewPayment {
            customer_id: fields::reference(&self.customer_id, ids::CUSTOMER, || {
                PaymentError::UnknownCustomer.into()
            })?,
            payment_date: fields::payment_date(&self.payment_date)?,
            currency: fields::currency(&self.currency)?,
            amount,
            method,
            reference: non_blank(self.reference),
            cash_account_id: fields::reference(&self.cash_account_id, ids::CASH_ACCOUNT, || {
                PaymentError::UnknownCashAccount.into()
            })?,
            allocations: fields::allocations(self.allocations, ids::AR_INVOICE, || {
                PaymentError::UnknownInvoice.into()
            })?,
        })
    }
}
