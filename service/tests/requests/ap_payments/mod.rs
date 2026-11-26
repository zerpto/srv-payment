//! Request tests of the vendor payments, ported from the monolith's.

mod a_draft_can_be_changed_and_cancelled;
mod allocations_are_applied_removed_and_voided;
pub mod body;
mod confirming_books_and_publishes_the_event;
mod refused_confirmations_leave_a_draft;
