use super::{Answer, Refusal};

/// Where a plan stands after [`super::drive`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriveOutcome {
    /// Every call went through: finish the change.
    Done(Vec<Answer>),
    /// Refused, and nothing of the plan is left booked: undo the change.
    Refused(Refusal),
    /// A reversal was refused after earlier reversals went through. They
    /// cannot be undone, so the plan stays for a retry.
    Stuck(Refusal),
}
