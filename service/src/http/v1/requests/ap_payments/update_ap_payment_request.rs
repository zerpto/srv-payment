use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::{
    helpers::non_blank,
    http::{nullable::Nullable, problem::Problem},
};

use super::{
    super::{fields, AllocationRequest},
    create_ap_payment_request::method,
    PaymentSourceRequest,
};
use crate::{
    http::ids,
    models::ap_payments::{PaymentChanges, PaymentError},
};

/// `PATCH /v1/ap/payments/{id}` (`ApPaymentUpdate`): only the fields sent
/// change; `allocations` replaces the whole list.
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct UpdateApPaymentRequest {
    #[serde(default)]
    pub vendor_id: Option<String>,
    #[serde(default)]
    pub payment_date: Option<String>,
    #[serde(default)]
    pub currency: Option<String>,
    #[serde(default)]
    pub amount: Option<String>,
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub method: Nullable<String>,
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub reference: Nullable<String>,
    #[serde(default)]
    pub paid_via: Option<PaymentSourceRequest>,
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub purchase_order_id: Nullable<String>,
    #[serde(default)]
    pub allocations: Option<Vec<AllocationRequest>>,
}

impl UpdateApPaymentRequest {
    /// # Errors
    ///
    /// As [`super::CreateApPaymentRequest::into_domain`], for the fields sent.
    pub fn into_domain(self) -> Result<PaymentChanges, Problem> {
        Ok(PaymentChanges {
            vendor_id: self
                .vendor_id
                .map(|id| {
                    fields::reference(&id, ids::VENDOR, || PaymentError::UnknownVendor.into())
                })
                .transpose()?,
            payment_date: self
                .payment_date
                .as_deref()
                .map(fields::payment_date)
                .transpose()?,
            currency: self.currency.as_deref().map(fields::currency).transpose()?,
            amount: self.amount.as_deref().map(fields::amount).transpose()?,
            method: self.method.into_change().map(method).transpose()?,
            reference: self.reference.into_change().map(non_blank),
            funding: self
                .paid_via
                .map(super::PaymentSourceRequest::into_domain)
                .transpose()?,
            purchase_order_id: self
                .purchase_order_id
                .into_change()
                .map(|id| {
                    non_blank(id)
                        .map(|id| {
                            fields::reference(&id, ids::PURCHASE_ORDER, || {
                                PaymentError::UnknownPurchaseOrder.into()
                            })
                        })
                        .transpose()
                })
                .transpose()?,
            allocations: self
                .allocations
                .map(|items| {
                    fields::allocations(items, ids::AP_INVOICE, || {
                        PaymentError::UnknownInvoice.into()
                    })
                })
                .transpose()?,
        })
    }
}
