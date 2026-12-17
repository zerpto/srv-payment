//! Down payments applied to vendor bills.
//!
//! On invoicing's request
//! (`zerpto.payment.v1.VendorPayments/ApplyDownPayments`): one row per bill,
//! so a bill has down payments applied at most once. While `pending`,
//! `request` holds the plan (the allocations and their journal calls) and the
//! lease; once `applied`, `response` holds the answer every repeat gets.

mod active_model_behavior;
mod applied;
mod apply;
mod down_payment_outcome;
mod down_payment_plan;
mod down_payment_request;
mod finish;
mod resume;
mod settle;
mod status;

pub use super::_entities::down_payment_applications::{ActiveModel, Column, Entity, Model};
pub use applied::{Applied, AppliedDownPayment};
pub use down_payment_outcome::DownPaymentOutcome;
pub use down_payment_plan::{DownPaymentPlan, PlannedShare};
pub use down_payment_request::DownPaymentRequest;
pub use status::Status;
