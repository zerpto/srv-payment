//! The events this service publishes, through the outbox. Their `data` is in
//! `contract.event/events/payment/`; only add fields.

use serde_json::Value;
use uuid::Uuid;
use zerpto_core::events::envelope::EventEnvelope;

/// `customer_payment.posted`: a customer payment was recorded and booked.
pub const CUSTOMER_PAYMENT_POSTED: &str = "customer_payment.posted";
/// `vendor_payment.posted`: a draft vendor payment was confirmed.
pub const VENDOR_PAYMENT_POSTED: &str = "vendor_payment.posted";
/// `vendor_payment.allocated`: more of a posted vendor payment was applied.
pub const VENDOR_PAYMENT_ALLOCATED: &str = "vendor_payment.allocated";
/// `vendor_payment.allocation_removed`: allocations were taken back from a
/// bill.
pub const VENDOR_PAYMENT_ALLOCATION_REMOVED: &str = "vendor_payment.allocation_removed";
/// `vendor_payment.voided`: a posted vendor payment was voided.
pub const VENDOR_PAYMENT_VOIDED: &str = "vendor_payment.voided";

/// The subject and envelope of one event: `zerpto.payment.<event_type>`.
#[must_use]
pub fn envelope(event_type: &str, tenant_id: Uuid, data: Value) -> (String, EventEnvelope) {
    (
        format!("zerpto.payment.{event_type}"),
        EventEnvelope::new(event_type, Some(tenant_id.to_string()), data),
    )
}
