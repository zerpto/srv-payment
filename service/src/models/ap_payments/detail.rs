use sea_orm::prelude::Decimal;

use super::Model;
use crate::models::{ap_payment_allocations, Share};

/// A vendor payment with what an API response needs.
#[derive(Debug)]
pub struct Detail {
    pub payment: Model,
    /// Every allocation row, oldest first.
    pub rows: Vec<ap_payment_allocations::Model>,
    /// What the payment applies to each bill (its rows added up), in the
    /// order the bills were first applied to.
    pub allocations: Vec<Share>,
    /// Amount minus allocations.
    pub unallocated: Decimal,
}
