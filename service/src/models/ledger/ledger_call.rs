use serde::{Deserialize, Serialize};

use super::{PostCall, ReverseCall};

/// One call of a plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LedgerCall {
    Post(PostCall),
    Reverse(ReverseCall),
}
