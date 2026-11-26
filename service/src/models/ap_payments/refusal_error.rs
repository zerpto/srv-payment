use zerpto_core::http::problem::Problem;

use super::PaymentError;
use crate::{
    grpc::peers::Peer,
    models::ledger::{Pending, Refusal, Role},
};

/// The error a refused plan answers with.
///
/// # Errors
///
/// `503 accounting_unavailable` for a refusal no request can cause (a source
/// rolled back earlier, an entry missing): a retry starts afresh.
pub(super) fn refusal_error(plan: &Pending, refusal: Refusal) -> Result<PaymentError, Problem> {
    Ok(match refusal {
        Refusal::PeriodClosed => PaymentError::PeriodClosed,
        Refusal::CurrencyMismatch => PaymentError::CurrencyMismatch,
        Refusal::AccountRefused(ids) => match plan.role_of(&ids) {
            Some(Role::Payable) => PaymentError::PayableAccountMissing,
            Some(Role::Advance) => PaymentError::AdvanceAccountMissing,
            Some(Role::Card) => PaymentError::UnknownCreditCard,
            _ => PaymentError::UnknownCashAccount,
        },
        Refusal::RolledBack | Refusal::NotFound => {
            tracing::error!(?refusal, "accounting refused a call no request can cause");
            return Err(Peer::Accounting.unavailable());
        }
    })
}
