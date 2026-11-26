use super::Model;
use crate::models::_entities::ar_payment_allocations;

/// A customer payment with what an API response needs.
#[derive(Debug)]
pub struct Detail {
    pub payment: Model,
    /// One per invoice.
    pub allocations: Vec<ar_payment_allocations::Model>,
}
