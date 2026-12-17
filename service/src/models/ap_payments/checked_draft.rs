use super::NewPayment;
use crate::models::Share;

/// A draft its peers accepted.
///
/// The vendor, `paid_via`, the purchase order and the bills exist and belong
/// together. Whether the bills can take the money is checked when the draft is
/// confirmed.
#[derive(Debug, Clone)]
pub struct CheckedDraft {
    pub new: NewPayment,
    /// One per bill.
    pub shares: Vec<Share>,
}
