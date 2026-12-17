//! `/v1` request bodies and queries.
//!
//! Each has an `into_domain()` that returns a domain value or a
//! `zerpto_core::http::problem::Problem`. The codes are
//! the monolith's (`invalid_amount`, `invalid_payment_date`, ...).

pub mod ap_payments;
pub mod ar_payments;
mod fields;
pub use fields::AllocationRequest;
