//! Vendor payments (AP): money paid to a vendor, applied to bills.
//!
//! Paid from a cash account or charged to a credit card. A payment starts as a draft
//! that can be changed or cancelled; confirming it books its entries through
//! accounting (see `models::ledger`). A posted payment can be applied to more
//! bills, have allocations taken back, or be voided.

mod abort;
mod active_model_behavior;
mod allocate;
mod allocation_accounts;
mod apply_changes;
mod cancel;
mod check_draft;
mod check_row_bills;
mod check_share_bills;
mod checked_draft;
mod confirm;
mod create;
mod detail;
mod details;
pub(crate) mod events;
mod filter;
mod find_for_tenant;
mod finish;
mod funding;
mod hold;
mod list_for_tenant;
mod lock;
mod method;
mod new_payment;
mod payment_changes;
mod payment_error;
mod refusal_error;
mod remove_allocation;
mod resolve_funding;
mod resume;
mod settle;
mod settled;
mod status;
mod unallocated;
mod void;

pub use super::_entities::ap_payments::{ActiveModel, Column, Entity, Model};
pub use checked_draft::CheckedDraft;
pub use detail::Detail;
pub use filter::Filter;
pub use funding::Funding;
pub use method::{DEFAULT_METHOD, METHODS};
pub use new_payment::NewPayment;
pub use payment_changes::PaymentChanges;
pub use payment_error::PaymentError;
pub use settled::Settled;
pub use status::Status;
