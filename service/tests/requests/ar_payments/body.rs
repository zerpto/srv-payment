use serde_json::{json, Value};

use crate::requests::support::Fixture;

/// A payment of 1,000,000 from `Fixture::Customer` into `Fixture::CashAccount`
/// applying `allocations` (invoice, amount).
pub fn body(allocations: &[(Fixture, &str)]) -> Value {
    json!({
        "customer_id": Fixture::Customer.id(),
        "payment_date": "2026-10-20",
        "currency": "IDR",
        "amount": "1000000.00",
        "method": "bank_transfer",
        "reference": "TRF-BCA-20261020-0087",
        "cash_account_id": Fixture::CashAccount.id(),
        "allocations": allocations
            .iter()
            .map(|(invoice, amount)| json!({ "invoice_id": invoice.id(), "amount": amount }))
            .collect::<Vec<_>>(),
    })
}
