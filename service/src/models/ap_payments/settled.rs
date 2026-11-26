use super::PaymentError;
use crate::models::ledger::Operation;

/// What [`super::Model::resume`] found and did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Settled {
    /// Nothing was pending.
    Nothing,
    /// Another request holds the pending change.
    Busy,
    /// A pending change was finished, or undone with the error it got.
    Finished {
        operation: Operation,
        result: Result<(), PaymentError>,
    },
}
