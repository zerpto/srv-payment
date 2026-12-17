//! This service's models.
//!
//! Every table has a single `id` primary key, a `UUIDv7`
//! generated in `ActiveModelBehavior::before_save`; the pattern is in
//! `zerpto_core::events::outbox` (`entity.rs` and `model.rs`). Other
//! services' records (customers, vendors, invoices, bills, purchase orders,
//! cash accounts, credit cards, journal entries) are plain UUID columns,
//! checked over gRPC (`grpc::peers`).

pub mod _entities;
pub mod ap_payment_allocations;
pub mod ap_payments;
pub mod ar_payment_allocations;
pub mod ar_payments;
pub mod down_payment_applications;
pub mod ledger;
mod new_allocation;
mod share;
mod sort;
mod sort_field;

pub use new_allocation::NewAllocation;
pub use share::{merge_shares, Share};
pub use sort::Sort;
pub use sort_field::SortField;
