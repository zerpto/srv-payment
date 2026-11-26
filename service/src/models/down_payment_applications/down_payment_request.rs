use chrono::NaiveDate;
use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// `ApplyDownPayments` as the model takes it, shape checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownPaymentRequest {
    pub tenant_id: Uuid,
    pub ap_invoice_id: Uuid,
    pub vendor_id: Uuid,
    /// No duplicates, at most 100.
    pub purchase_order_ids: Vec<Uuid>,
    /// The most to apply, above zero.
    pub amount: Decimal,
    /// Upper case ISO 4217.
    pub currency: String,
    /// The bill's date: the allocations count from it and are booked on it.
    pub date: NaiveDate,
}
