use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_payment::app::App;

use super::body::{body, draft};
use crate::requests::support::{call, message, outbox_events, token_for, Fixture, Stubs};

#[tokio::test]
#[serial]
async fn a_draft_can_be_changed_and_cancelled() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));

        let path = draft(&request, &token, body("1000000.00", &[(Fixture::Bill, "700000.00")])).await;
        let (_, shown) = call(&request, "GET", &path, &token, None, None).await;
        let payment = &shown["data"];
        assert_eq!(payment["status"], "draft");
        assert_eq!(payment["method"], "bank_transfer");
        assert_eq!(payment["paid_via"]["cash_account_id"], Fixture::CashAccount.id());
        assert_eq!(payment["paid_via"]["credit_card_id"], serde_json::Value::Null);
        assert_eq!(payment["unallocated_amount"], "300000.00");
        assert_eq!(payment["journal_entry_id"], serde_json::Value::Null);

        // Charged to a card instead: no method; allocations replaced.
        let (status, changed) = call(
            &request,
            "PATCH",
            &path,
            &token,
            Some(json!({
                "paid_via": { "credit_card_id": Fixture::CreditCard.id() },
                "reference": null,
                "allocations": [
                    { "invoice_id": Fixture::SecondBill.id(), "amount": "200000.00" },
                    { "invoice_id": Fixture::SecondBill.id(), "amount": "100000.00" }
                ]
            })),
            None,
        )
        .await;
        assert_eq!(status, 200, "{changed}");
        let payment = &changed["data"];
        assert_eq!(payment["method"], serde_json::Value::Null);
        assert_eq!(payment["reference"], serde_json::Value::Null);
        assert_eq!(payment["paid_via"]["credit_card_id"], Fixture::CreditCard.id());
        assert_eq!(
            payment["allocations"],
            json!([{ "invoice_id": Fixture::SecondBill.id(), "amount": "300000.00" }])
        );

        let (status, resp) = call(
            &request,
            "PATCH",
            &path,
            &token,
            Some(json!({ "allocations": [{ "invoice_id": Fixture::OtherVendorsBill.id(), "amount": "1" }] })),
            None,
        )
        .await;
        assert_eq!((status, message(&resp)), (422, "A bill or the purchase order belongs to another vendor.".to_string()));
        let (status, resp) = call(
            &request,
            "PATCH",
            &path,
            &token,
            Some(json!({ "purchase_order_id": Fixture::OtherPurchaseOrder.id() })),
            None,
        )
        .await;
        assert_eq!((status, message(&resp)), (422, "A bill or the purchase order belongs to another vendor.".to_string()));
        let (status, resp) = call(
            &request,
            "PATCH",
            &path,
            &token,
            Some(json!({ "paid_via": { "cash_account_id": null, "credit_card_id": null } })),
            None,
        )
        .await;
        assert_eq!((status, message(&resp)), (422, "Set one of `paid_via.cash_account_id` and `paid_via.credit_card_id`.".to_string()));
        let (status, resp) = call(
            &request,
            "PATCH",
            &path,
            &token,
            Some(json!({ "paid_via": { "cash_account_id": Fixture::CashAccount.id(), "credit_card_id": Fixture::CreditCard.id() } })),
            None,
        )
        .await;
        assert_eq!((status, message(&resp)), (422, "Set only one of `paid_via.cash_account_id` and `paid_via.credit_card_id`.".to_string()));
        let (status, resp) = call(
            &request,
            "PATCH",
            &path,
            &token,
            Some(json!({ "paid_via": { "credit_card_id": Fixture::ArchivedCreditCard.id() } })),
            None,
        )
        .await;
        assert_eq!((status, message(&resp)), (422, "The credit card is archived and takes no new charges.".to_string()));

        let cancel = format!("{path}/cancel");
        let (status, cancelled) = call(&request, "POST", &cancel, &token, None, None).await;
        assert_eq!(status, 200, "{cancelled}");
        assert_eq!(cancelled["data"]["status"], "cancelled");
        let (status, resp) = call(&request, "PATCH", &path, &token, Some(json!({ "reference": "x" })), None).await;
        assert_eq!((status, message(&resp)), (409, "Only a draft payment can be changed.".to_string()));
        let (status, resp) = call(&request, "POST", &format!("{path}/confirm"), &token, None, None).await;
        assert_eq!((status, message(&resp)), (409, "Only a draft payment can be posted.".to_string()));
        let (_, list) = call(&request, "GET", "/v1/ap/payments?status=cancelled", &token, None, None).await;
        assert_eq!(list["data"].as_array().unwrap().len(), 1);

        // Drafts and cancellations reach neither accounting nor the outbox.
        assert!(stubs.entries().is_empty());
        assert!(outbox_events(&ctx, tenant).await.is_empty());
    })
    .await;
}
