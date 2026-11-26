//! `/v1` route handlers: parse, call a model method, render.

mod access;
pub mod ap_payments;
pub mod ar_payments;
mod problems;

pub use access::Access;
