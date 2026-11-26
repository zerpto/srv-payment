use crate::models::{ledger::Pending, Share};

use super::NewPayment;

/// A customer payment its peers accepted, with the journal call that books it.
#[derive(Debug, Clone)]
pub struct CheckedPayment {
    pub new: NewPayment,
    /// One per invoice.
    pub shares: Vec<Share>,
    /// The `AR_PAYMENT` entry to post; its source id is the payment's id,
    /// filled in by `begin`.
    pub plan: Pending,
}
