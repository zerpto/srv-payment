use uuid::Uuid;

use super::{AccountRole, Role};

/// The accounts a plan of allocations books on: Accounts Payable, then Vendor
/// Advances.
#[must_use]
pub fn payable_advance_roles(payable: Uuid, advance: Uuid) -> Vec<AccountRole> {
    vec![
        AccountRole {
            account_id: payable,
            role: Role::Payable,
        },
        AccountRole {
            account_id: advance,
            role: Role::Advance,
        },
    ]
}
