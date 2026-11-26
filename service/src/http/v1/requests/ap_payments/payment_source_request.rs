use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::http::problem::Problem;

use super::super::fields;
use crate::{
    http::ids,
    models::ap_payments::{Funding, PaymentError},
};

/// `paid_via`: exactly one of the two.
#[derive(Debug, Clone, Default, Deserialize, Serialize, Validate, TS)]
pub struct PaymentSourceRequest {
    #[serde(default)]
    pub cash_account_id: Option<String>,
    #[serde(default)]
    pub credit_card_id: Option<String>,
}

impl PaymentSourceRequest {
    /// # Errors
    ///
    /// `422 funding_source_required` when neither is set,
    /// `422 funding_source_conflict` when both are, and the unknown-record
    /// errors for an id of the wrong kind.
    pub fn into_domain(self) -> Result<Funding, Problem> {
        let set = |value: Option<String>| value.filter(|v| !v.trim().is_empty());
        match (set(self.cash_account_id), set(self.credit_card_id)) {
            (Some(id), None) => Ok(Funding::CashAccount(fields::reference(
                &id,
                ids::CASH_ACCOUNT,
                || PaymentError::UnknownCashAccount.into(),
            )?)),
            (None, Some(id)) => Ok(Funding::CreditCard(fields::reference(
                &id,
                ids::CREDIT_CARD,
                || PaymentError::UnknownCreditCard.into(),
            )?)),
            (None, None) => Err(Problem::unprocessable(
                "funding_source_required",
                "Set one of `paid_via.cash_account_id` and `paid_via.credit_card_id`.",
            )
            .field("paid_via")),
            (Some(_), Some(_)) => Err(Problem::unprocessable(
                "funding_source_conflict",
                "Set only one of `paid_via.cash_account_id` and `paid_via.credit_card_id`.",
            )
            .field("paid_via")),
        }
    }
}
