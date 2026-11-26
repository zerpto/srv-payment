use sea_orm::prelude::Decimal;
use serde_json::json;
use zerpto_core::{events::envelope::EventEnvelope, helpers::format_amount};

use super::Model;
use crate::{
    events::published::{self, CUSTOMER_PAYMENT_POSTED},
    models::_entities::ar_payment_allocations,
};

impl Model {
    /// `customer_payment.posted` of a payment just booked: its subject and
    /// envelope.
    #[must_use]
    pub(super) fn posted_event(
        &self,
        allocations: &[ar_payment_allocations::Model],
    ) -> (String, EventEnvelope) {
        let allocated: Decimal = allocations.iter().map(|a| a.amount).sum();
        let data = json!({
            "tenant_id": self.tenant_id,
            "payment_id": self.id,
            "customer_id": self.customer_id,
            "payment_date": self.payment_date,
            "currency": self.currency,
            "amount": format_amount(&self.amount),
            "method": self.method,
            "reference": self.reference,
            "cash_account_id": self.cash_account_id,
            "journal_entry_id": self.journal_entry_id,
            "allocations": allocations
                .iter()
                .map(|a| json!({
                    "invoice_id": a.ar_invoice_id,
                    "amount": format_amount(&a.amount),
                    "allocation_id": a.id,
                }))
                .collect::<Vec<_>>(),
            "allocated_amount": format_amount(&allocated),
            "unallocated_amount": format_amount(&(self.amount - allocated)),
        });
        published::envelope(CUSTOMER_PAYMENT_POSTED, self.tenant_id, data)
    }
}
