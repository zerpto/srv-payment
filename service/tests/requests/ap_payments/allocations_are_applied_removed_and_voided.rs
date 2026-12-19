use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_payment::app::App;
use zerpto_proto::accounting::v1::JournalSourceType;

use super::body::{body, draft};
use crate::requests::support::{call, message, outbox_events, token_for, Fixture, Stubs};

#[tokio::test]
#[serial]
async fn allocations_are_applied_removed_and_voided() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        // A down payment: no bills, against the purchase order.
        let mut payload = body("1000000.00", &[]);
        payload["purchase_order_id"] = Fixture::PurchaseOrder.id().into();
        let path = draft(&request, &token, payload).await;
        let (status, resp) = call(&request, "POST", &format!("{path}/allocations"), &token,
            Some(json!({ "allocations": [{ "invoice_id": Fixture::Bill.id(), "amount": "1" }] })), None).await;
        assert_eq!((status, message(&resp)), (409, "Allocations are made on a posted payment.".to_string()));
        let (status, _) = call(&request, "POST", &format!("{path}/confirm"), &token, None, None).await;
        assert_eq!(status, 200);
        let (_, list) = call(&request, "GET", &format!("/v1/ap/payments?purchase_order_id={}", Fixture::PurchaseOrder.id()), &token, None, None).await;
        assert_eq!(list["data"].as_array().unwrap().len(), 1);

        // Applied twice to the same bill: two allocations, shown as one.
        let allocate = |amount: &'static str| {
            let request = &request;
            let token = token.clone();
            let path = path.clone();
            async move {
                call(
                    request,
                    "POST",
                    &format!("{path}/allocations"),
                    &token,
                    Some(json!({ "allocations": [{ "invoice_id": Fixture::Bill.id(), "amount": amount }] })),
                    None,
                )
                .await
            }
        };
        let (status, resp) = allocate("300000.00").await;
        assert_eq!(status, 200, "{resp}");
        let (status, resp) = allocate("200000.00").await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(
            resp["data"]["allocations"],
            json!([{ "invoice_id": Fixture::Bill.id(), "amount": "500000.00" }])
        );
        assert_eq!(resp["data"]["unallocated_amount"], "500000.00");
        let (status, resp) = allocate("600000.00").await;
        assert_eq!((status, message(&resp)), (422, "The allocations add up to more than what is left of the payment.".to_string()));

        let allocation_entries: Vec<_> = stubs
            .entries()
            .into_iter()
            .filter(|(source, ..)| *source == JournalSourceType::ApPaymentAllocation)
            .collect();
        assert_eq!(allocation_entries.len(), 2);

        let events = outbox_events(&ctx, tenant).await;
        assert_eq!(events.len(), 3);
        assert_eq!(events[1].0, "zerpto.payment.vendor_payment.allocated");
        assert_eq!(events[1].1["data"]["cause"], "manual");
        assert_eq!(events[1].1["data"]["allocated_amount"], "300000.00");
        assert_eq!(events[2].1["data"]["unallocated_amount"], "500000.00");

        // Taking the bill back removes both allocations.
        let remove = format!("{path}/allocations/{}", Fixture::Bill.id());
        let (status, _) = call(&request, "DELETE", &remove, &token, None, None).await;
        assert_eq!(status, 204);
        let (status, resp) = call(&request, "DELETE", &remove, &token, None, None).await;
        assert_eq!((status, message(&resp)), (404, "This payment has no allocation on that bill.".to_string()));
        let events = outbox_events(&ctx, tenant).await;
        let (subject, removed) = &events[3];
        assert_eq!(subject, "zerpto.payment.vendor_payment.allocation_removed");
        let removed = &removed["data"];
        assert_eq!(removed["allocations"].as_array().unwrap().len(), 2);
        assert_eq!(removed["removed_amount"], "500000.00");
        assert_eq!(removed["unallocated_amount"], "1000000.00");
        assert!(removed["allocations"][0]["reversal_journal_entry_id"].is_string());
        assert!(removed["allocations"][0]["allocated_on"].is_string());
        assert!(stubs
            .entries()
            .iter()
            .filter(|(source, ..)| *source == JournalSourceType::ApPaymentAllocation)
            .all(|(.., entry)| entry.reversal_entry_id.is_some()));

        // Applied again, then the whole payment voided.
        let (status, _) = allocate("400000.00").await;
        assert_eq!(status, 200);
        let (status, voided) = call(&request, "POST", &format!("{path}/void"), &token, None, None).await;
        assert_eq!(status, 200, "{voided}");
        assert_eq!(voided["data"]["status"], "void");
        assert_eq!(voided["data"]["allocations"], json!([]));
        assert!(stubs.entries().iter().all(|(.., entry)| entry.reversal_entry_id.is_some()));
        let events = outbox_events(&ctx, tenant).await;
        let (subject, event) = events.last().unwrap();
        assert_eq!(subject, "zerpto.payment.vendor_payment.voided");
        let data = &event["data"];
        assert_eq!(data["allocations"].as_array().unwrap().len(), 1);
        assert_eq!(data["allocated_amount"], "400000.00");
        assert_eq!(data["unallocated_amount"], "600000.00");
        assert!(data["reversal_journal_entry_id"].is_string());
        assert!(data["voided_on"].is_string());

        let (status, resp) = call(&request, "POST", &format!("{path}/void"), &token, None, None).await;
        assert_eq!(status, 200, "voiding again answers the void payment: {resp}");
        let (status, resp) = allocate("1.00").await;
        assert_eq!((status, message(&resp)), (409, "Allocations are made on a posted payment.".to_string()));
    })
    .await;
}
