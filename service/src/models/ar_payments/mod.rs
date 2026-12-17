//! Customer payments (AR): money a customer paid, applied to their invoices.
//!
//! Posted at once: recorded in `posting` with its journal call pending, and
//! `posted` once accounting booked it (see `models::ledger`). A payment in
//! `posting` is not shown by the API.

mod abort;
mod active_model_behavior;
mod begin;
mod check;
mod checked_payment;
mod detail;
mod details;
mod filter;
mod find_for_tenant;
mod finish;
mod list_for_tenant;
mod method;
mod new_payment;
mod payment_error;
mod posted_event;
mod resume;
mod settle;
mod status;

pub use super::_entities::ar_payments::{ActiveModel, Column, Entity, Model};
pub use checked_payment::CheckedPayment;
pub use detail::Detail;
pub use filter::Filter;
pub use method::METHODS;
pub use new_payment::NewPayment;
pub use payment_error::PaymentError;
pub use status::Status;
