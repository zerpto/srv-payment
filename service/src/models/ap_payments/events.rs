//! The `data` of the `vendor_payment.*` events (schemas in
//! `contract.event/events/payment/`). Ids are plain UUIDs, amounts decimal
//! strings with two decimals. Only add fields.

use chrono::NaiveDate;
use sea_orm::prelude::Decimal;
use serde_json::{json, Map, Value};
use uuid::Uuid;
use zerpto_core::{events::envelope::EventEnvelope, helpers::format_amount};

use super::Model;
use crate::{
    events::published::{
        self, VENDOR_PAYMENT_ALLOCATED, VENDOR_PAYMENT_ALLOCATION_REMOVED, VENDOR_PAYMENT_POSTED,
        VENDOR_PAYMENT_VOIDED,
    },
    models::ap_payment_allocations,
};

/// An allocation as an event names it, with the entry that reversed it when
/// it was taken back.
pub(crate) struct EventAllocation<'a> {
    pub row: &'a ap_payment_allocations::Model,
    pub reversal_journal_entry_id: Option<Uuid>,
}

impl Model {
    /// The fields every `vendor_payment.*` event starts with.
    fn event_base(&self) -> Map<String, Value> {
        let mut data = Map::new();
        data.insert("tenant_id".into(), json!(self.tenant_id));
        data.insert("payment_id".into(), json!(self.id));
        data.insert("vendor_id".into(), json!(self.vendor_id));
        data.insert("payment_date".into(), json!(self.payment_date));
        data.insert("currency".into(), json!(self.currency));
        data.insert("amount".into(), json!(format_amount(&self.amount)));
        data.insert("method".into(), json!(self.method));
        data.insert("reference".into(), json!(self.reference));
        data.insert("cash_account_id".into(), json!(self.cash_account_id));
        data.insert("credit_card_id".into(), json!(self.credit_card_id));
        data.insert("purchase_order_id".into(), json!(self.purchase_order_id));
        data.insert("journal_entry_id".into(), json!(self.journal_entry_id));
        data
    }

    fn allocation_json(allocation: &EventAllocation<'_>, with_date: bool) -> Value {
        let row = allocation.row;
        let mut entry = Map::new();
        entry.insert("invoice_id".into(), json!(row.ap_invoice_id));
        entry.insert("amount".into(), json!(format_amount(&row.amount)));
        entry.insert("allocation_id".into(), json!(row.id));
        if with_date {
            entry.insert("allocated_on".into(), json!(row.allocated_on));
        }
        entry.insert("journal_entry_id".into(), json!(row.journal_entry_id));
        if let Some(reversal) = allocation.reversal_journal_entry_id {
            entry.insert("reversal_journal_entry_id".into(), json!(reversal));
        }
        Value::Object(entry)
    }

    fn sum(allocations: &[EventAllocation<'_>]) -> Decimal {
        allocations.iter().map(|a| a.row.amount).sum()
    }

    /// `vendor_payment.posted`: the payment as just confirmed, with the
    /// allocations booked with it.
    pub(crate) fn posted_event(
        &self,
        allocations: &[EventAllocation<'_>],
    ) -> (String, EventEnvelope) {
        let allocated = Self::sum(allocations);
        let mut data = self.event_base();
        data.insert(
            "allocations".into(),
            Value::Array(
                allocations
                    .iter()
                    .map(|a| Self::allocation_json(a, false))
                    .collect(),
            ),
        );
        data.insert("allocated_amount".into(), json!(format_amount(&allocated)));
        data.insert(
            "unallocated_amount".into(),
            json!(format_amount(&(self.amount - allocated))),
        );
        published::envelope(VENDOR_PAYMENT_POSTED, self.tenant_id, Value::Object(data))
    }

    /// `vendor_payment.allocated`: the allocations one call made.
    pub(crate) fn allocated_event(
        &self,
        cause: &str,
        allocated_on: NaiveDate,
        allocations: &[EventAllocation<'_>],
        unallocated: Decimal,
    ) -> (String, EventEnvelope) {
        let mut data = self.event_base();
        data.insert("cause".into(), json!(cause));
        data.insert("allocated_on".into(), json!(allocated_on));
        data.insert(
            "allocations".into(),
            Value::Array(
                allocations
                    .iter()
                    .map(|a| Self::allocation_json(a, false))
                    .collect(),
            ),
        );
        data.insert(
            "allocated_amount".into(),
            json!(format_amount(&Self::sum(allocations))),
        );
        data.insert(
            "unallocated_amount".into(),
            json!(format_amount(&unallocated)),
        );
        published::envelope(
            VENDOR_PAYMENT_ALLOCATED,
            self.tenant_id,
            Value::Object(data),
        )
    }

    /// `vendor_payment.allocation_removed`: the allocations taken back from
    /// one bill.
    pub(crate) fn removed_event(
        &self,
        removed_on: NaiveDate,
        allocations: &[EventAllocation<'_>],
        unallocated: Decimal,
    ) -> (String, EventEnvelope) {
        let mut data = self.event_base();
        data.insert("removed_on".into(), json!(removed_on));
        data.insert(
            "allocations".into(),
            Value::Array(
                allocations
                    .iter()
                    .map(|a| Self::allocation_json(a, true))
                    .collect(),
            ),
        );
        data.insert(
            "removed_amount".into(),
            json!(format_amount(&Self::sum(allocations))),
        );
        data.insert(
            "unallocated_amount".into(),
            json!(format_amount(&unallocated)),
        );
        published::envelope(
            VENDOR_PAYMENT_ALLOCATION_REMOVED,
            self.tenant_id,
            Value::Object(data),
        )
    }

    /// `vendor_payment.voided`: the payment as it stood at the void, with
    /// the allocations the void removed.
    pub(crate) fn voided_event(
        &self,
        allocations: &[EventAllocation<'_>],
    ) -> (String, EventEnvelope) {
        let allocated = Self::sum(allocations);
        let mut data = self.event_base();
        data.insert("voided_on".into(), json!(self.voided_on));
        data.insert(
            "reversal_journal_entry_id".into(),
            json!(self.reversal_journal_entry_id),
        );
        data.insert(
            "allocations".into(),
            Value::Array(
                allocations
                    .iter()
                    .map(|a| Self::allocation_json(a, false))
                    .collect(),
            ),
        );
        data.insert("allocated_amount".into(), json!(format_amount(&allocated)));
        data.insert(
            "unallocated_amount".into(),
            json!(format_amount(&(self.amount - allocated))),
        );
        published::envelope(VENDOR_PAYMENT_VOIDED, self.tenant_id, Value::Object(data))
    }
}
