//! What a vendor payment applied to one bill. Never merged: applying more to
//! a bill later makes a new row, each booked by its own
//! `AP_PAYMENT_ALLOCATION` journal entry.

mod active_model_behavior;
mod allocation_status;
mod cause;

pub use super::_entities::ap_payment_allocations::{ActiveModel, Column, Entity, Model};
pub use allocation_status::AllocationStatus;
pub use cause::Cause;
