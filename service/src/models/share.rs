use sea_orm::prelude::Decimal;
use uuid::Uuid;

use super::NewAllocation;

/// What one call applies to one invoice or bill: the allocations naming it,
/// added up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Share {
    pub invoice_id: Uuid,
    pub amount: Decimal,
}

/// The allocations of a request, one share per invoice in the order each was
/// first named (an invoice named twice is paid once, with the sum).
#[must_use]
pub fn merge_shares(allocations: &[NewAllocation]) -> Vec<Share> {
    let mut shares: Vec<Share> = Vec::with_capacity(allocations.len());
    for allocation in allocations {
        match shares
            .iter_mut()
            .find(|share| share.invoice_id == allocation.invoice_id)
        {
            Some(share) => share.amount += allocation.amount,
            None => shares.push(Share {
                invoice_id: allocation.invoice_id,
                amount: allocation.amount,
            }),
        }
    }
    shares
}
