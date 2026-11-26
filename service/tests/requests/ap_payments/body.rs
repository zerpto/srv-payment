use serde_json::{json, Value};

use crate::requests::support::{call, Fixture};
use loco_rs::TestServer;

/// A payment of `amount` to `Fixture::Vendor` from `Fixture::CashAccount`
/// applying `allocations` (bill, amount).
pub fn body(amount: &str, allocations: &[(Fixture, &str)]) -> Value {
    json!({
        "vendor_id": Fixture::Vendor.id(),
        "payment_date": "2026-10-12",
        "currency": "IDR",
        "amount": amount,
        "reference": "TRF-20261012-0087",
        "paid_via": { "cash_account_id": Fixture::CashAccount.id(), "credit_card_id": null },
        "allocations": allocations
            .iter()
            .map(|(bill, amount)| json!({ "invoice_id": bill.id(), "amount": amount }))
            .collect::<Vec<_>>(),
    })
}

/// Creates a draft and answers its path.
pub async fn draft(request: &TestServer, token: &str, payload: Value) -> String {
    let (status, created) = call(
        request,
        "POST",
        "/v1/ap/payments",
        token,
        Some(payload),
        None,
    )
    .await;
    assert_eq!(status, 201, "{created}");
    format!(
        "/v1/ap/payments/{}",
        created["data"]["id"].as_str().unwrap()
    )
}

/// The plain UUID of a payment path.
pub fn uuid_of(path: &str) -> String {
    path.rsplit('/')
        .next()
        .unwrap()
        .trim_start_matches("apy-")
        .to_string()
}
