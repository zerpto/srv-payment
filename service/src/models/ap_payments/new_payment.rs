use chrono::NaiveDate;
use sea_orm::prelude::Decimal;
use uuid::Uuid;

use super::Funding;
use crate::models::NewAllocation;

/// A vendor payment as the request describes it (or a draft with changes
/// merged in), shape checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewPayment {
    pub vendor_id: Uuid,
    pub payment_date: NaiveDate,
    /// Upper case ISO 4217.
    pub currency: String,
    pub amount: Decimal,
    /// One of [`super::METHODS`] for a cash payment; `None` for a card.
    pub method: Option<String>,
    pub reference: Option<String>,
    pub funding: Funding,
    pub purchase_order_id: Option<Uuid>,
    pub allocations: Vec<NewAllocation>,
}
