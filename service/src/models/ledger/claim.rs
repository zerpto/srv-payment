use super::Attempt;

/// What [`super::claim`] found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Claim {
    /// The pending change is this request's to finish now.
    Claimed(Attempt),
    /// Another request holds it.
    Held,
    /// Nothing is pending.
    Free,
}
