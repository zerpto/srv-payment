use chrono::NaiveDate;
use sea_orm::prelude::Decimal;
use uuid::Uuid;

use super::{Detail, Funding, NewPayment, DEFAULT_METHOD};
use crate::models::NewAllocation;

/// A `PATCH` of a draft: `None` leaves a field alone, `Some(None)` clears a
/// nullable one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PaymentChanges {
    pub vendor_id: Option<Uuid>,
    pub payment_date: Option<NaiveDate>,
    pub currency: Option<String>,
    pub amount: Option<Decimal>,
    pub method: Option<Option<String>>,
    pub reference: Option<Option<String>>,
    pub funding: Option<Funding>,
    pub purchase_order_id: Option<Option<Uuid>>,
    /// Replaces the whole list.
    pub allocations: Option<Vec<NewAllocation>>,
}

impl PaymentChanges {
    /// The draft as it is after the changes.
    #[must_use]
    pub fn merge(self, current: &Detail) -> NewPayment {
        let payment = &current.payment;
        let funding = self.funding.unwrap_or_else(|| payment.funding());
        let method = match funding {
            Funding::CreditCard(_) => None,
            Funding::CashAccount(_) => Some(
                self.method
                    .unwrap_or_else(|| payment.method.clone())
                    .unwrap_or_else(|| DEFAULT_METHOD.to_string()),
            ),
        };
        NewPayment {
            vendor_id: self.vendor_id.unwrap_or(payment.vendor_id),
            payment_date: self.payment_date.unwrap_or(payment.payment_date),
            currency: self.currency.unwrap_or_else(|| payment.currency.clone()),
            amount: self.amount.unwrap_or(payment.amount),
            method,
            reference: self.reference.unwrap_or_else(|| payment.reference.clone()),
            funding,
            purchase_order_id: self.purchase_order_id.unwrap_or(payment.purchase_order_id),
            allocations: self.allocations.unwrap_or_else(|| {
                current
                    .allocations
                    .iter()
                    .map(|share| NewAllocation {
                        invoice_id: share.invoice_id,
                        amount: share.amount,
                    })
                    .collect()
            }),
        }
    }
}
