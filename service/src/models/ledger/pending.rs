use chrono::NaiveDate;
use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};

use super::{AccountRole, LedgerCall, Operation, Role};

/// A change written but not yet known to be booked: what is stored in a
/// payment's `pending_request`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pending {
    pub operation: Operation,
    /// The date the change counts from: the payment date for a posting, the
    /// tenant's date of the call for an allocation, a removal or a void.
    pub date: NaiveDate,
    /// The allocations the change makes or takes back, in call order.
    pub allocation_ids: Vec<Uuid>,
    pub calls: Vec<LedgerCall>,
    /// The accounts the calls post to, by role.
    #[serde(default)]
    pub accounts: Vec<AccountRole>,
}

impl Pending {
    /// The role of the first of `account_ids` this plan knows.
    #[must_use]
    pub fn role_of(&self, account_ids: &[Uuid]) -> Option<Role> {
        account_ids.iter().find_map(|id| {
            self.accounts
                .iter()
                .find(|account| account.account_id == *id)
                .map(|account| account.role)
        })
    }

    /// # Errors
    ///
    /// When it cannot be written as JSON.
    pub fn to_json(&self) -> ModelResult<serde_json::Value> {
        serde_json::to_value(self).map_err(ModelError::wrap)
    }

    /// # Errors
    ///
    /// When the stored value is not a plan.
    pub fn from_json(value: &serde_json::Value) -> ModelResult<Self> {
        serde_json::from_value(value.clone()).map_err(ModelError::wrap)
    }
}
