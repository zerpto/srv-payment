//! How a payment books its journal entries through accounting, and stays
//! consistent when an answer is lost.
//!
//! Every change that books something goes in four steps:
//!
//! 1. Ask the peers that can refuse (no transaction open).
//! 2. In one transaction, write the change as *pending*: the rows it needs
//!    (an AR payment in `posting`, allocations in `pending`) and the
//!    [`Pending`] plan of journal calls, under a short lease ([`Attempt`]).
//! 3. Make the calls, in order, with no transaction open ([`drive`]). Each is
//!    keyed by `(tenant, source type, source id)` in accounting, so repeating
//!    one books nothing new.
//! 4. In one transaction, finish: store the entry ids, clear the plan and put
//!    the event in the outbox. A refusal instead undoes step 2 (after
//!    reversing what the same plan already booked, so nothing is left booked
//!    without a payment).
//!
//! When an answer or the local commit is lost, the plan stays. The next call
//! on the same payment (the same request again, with or without its
//! `Idempotency-Key`), the same `ApplyDownPayments` request, or the
//! `payment:resume` task sends the stored calls again and finishes.

mod account_role;
mod answer;
mod attempt;
mod claim;
mod drive;
mod drive_outcome;
mod journal_line;
mod lease;
mod ledger_call;
mod operation;
mod payable_advance_roles;
mod pending;
mod post_call;
mod refusal;
mod reverse_call;
mod roll_back;
mod run;
mod source;
mod table;

pub use account_role::{AccountRole, Role};
pub use answer::Answer;
pub use attempt::Attempt;
pub use claim::Claim;
pub use drive::drive;
pub use drive_outcome::DriveOutcome;
pub use journal_line::JournalLine;
pub use lease::{claim, due, release};
pub use ledger_call::LedgerCall;
pub use operation::Operation;
pub use payable_advance_roles::payable_advance_roles;
pub use pending::Pending;
pub use post_call::PostCall;
pub use refusal::Refusal;
pub use reverse_call::ReverseCall;
pub use roll_back::roll_back;
pub use run::{run, RunOutcome};
pub use source::Source;
pub use table::Table;
