use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::http::problem::Problem;

use super::super::{fields, AllocationRequest};
use crate::{
    http::ids,
    models::{ap_payments::PaymentError, NewAllocation},
};

/// `POST /v1/ap/payments/{id}/allocations` (`AllocationsInput`).
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct AllocateRequest {
    pub allocations: Vec<AllocationRequest>,
}

impl AllocateRequest {
    /// # Errors
    ///
    /// `422 invalid_allocation` for an empty list or a malformed amount,
    /// `422 unknown_invoice` for an id that is not a bill id.
    pub fn into_domain(self) -> Result<Vec<NewAllocation>, Problem> {
        if self.allocations.is_empty() {
            return Err(
                Problem::unprocessable("invalid_allocation", "Name at least one bill.")
                    .field("allocations"),
            );
        }
        fields::allocations(self.allocations, ids::AP_INVOICE, || {
            PaymentError::UnknownInvoice.into()
        })
    }
}
