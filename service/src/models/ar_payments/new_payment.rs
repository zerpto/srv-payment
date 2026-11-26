use chrono::NaiveDate;
use sea_orm::prelude::Decimal;
use uuid::Uuid;

use crate::models::NewAllocation;

/// A customer payment as the request describes it, shape checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewPayment {
    pub customer_id: Uuid,
    pub payment_date: NaiveDate,
    /// Upper case ISO 4217.
    pub currency: String,
    pub amount: Decimal,
    /// One of [`super::METHODS`].
    pub method: String,
    pub reference: Option<String>,
    pub cash_account_id: Uuid,
    pub allocations: Vec<NewAllocation>,
}
