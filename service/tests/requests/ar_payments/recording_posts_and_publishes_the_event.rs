use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_payment::app::App;
use zerpto_proto::accounting::v1::JournalSourceType;

use super::body::body;
use crate::requests::support::{call, outbox_events, token_for, Fixture, Stubs};

#[tokio::test]
#[serial]
async fn recording_posts_and_publishes_the_event() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        // The same invoice named twice is paid once, with the sum.
        let payload = body(&[
            (Fixture::Invoice, "400000.00"),
            (Fixture::Invoice, "200000"),
        ]);
        let (status, created) = call(
            &request,
            "POST",
            "/v1/ar/payments",
            &token,
            Some(payload),
            None,
        )
        .await;
        assert_eq!(status, 201, "{created}");
        let payment = &created["data"];
        assert!(payment["id"].as_str().unwrap().starts_with("rcp-"));
        assert_eq!(payment["amount"], "1000000.00");
        assert_eq!(payment["allocations"].as_array().unwrap().len(), 1);
        assert_eq!(
            payment["allocations"][0]["invoice_id"],
            Fixture::Invoice.id()
        );
        assert_eq!(payment["allocations"][0]["amount"], "600000.00");
        assert!(payment["journal_entry_id"]
            .as_str()
            .unwrap()
            .starts_with("jen-"));

        // One AR_PAYMENT entry: Dr cash, Cr receivable (allocated), Cr
        // unearned revenue (the rest).
        let entries = stubs.entries();
        assert_eq!(entries.len(), 1);
        let (source, source_id, entry) = &entries[0];
        assert_eq!(*source, JournalSourceType::ArPayment);
        let payment_uuid = payment["id"].as_str().unwrap().trim_start_matches("rcp-");
        assert_eq!(source_id, payment_uuid);
        let lines: Vec<(String, String, String)> = entry
            .request
            .lines
            .iter()
            .map(|l| (l.account_id.clone(), l.debit.clone(), l.credit.clone()))
            .collect();
        assert_eq!(
            lines,
            vec![
                (Fixture::CashLedger.id(), "1000000.00".into(), "0.00".into()),
                (Fixture::Receivable.id(), "0.00".into(), "600000.00".into()),
                (Fixture::Unearned.id(), "0.00".into(), "400000.00".into()),
            ]
        );

        let events = outbox_events(&ctx, tenant).await;
        assert_eq!(events.len(), 1);
        let (subject, event) = &events[0];
        assert_eq!(subject, "zerpto.payment.customer_payment.posted");
        assert_eq!(event["type"], "customer_payment.posted");
        let data = &event["data"];
        assert_eq!(data["payment_id"], payment_uuid);
        assert_eq!(data["customer_id"], Fixture::Customer.uuid().to_string());
        assert_eq!(
            data["cash_account_id"],
            Fixture::CashAccount.uuid().to_string()
        );
        assert_eq!(data["journal_entry_id"], entry.journal_entry_id.to_string());
        assert_eq!(
            data["allocations"][0]["invoice_id"],
            Fixture::Invoice.uuid().to_string()
        );
        assert_eq!(data["allocations"][0]["amount"], "600000.00");
        assert!(data["allocations"][0]["allocation_id"].is_string());
        assert_eq!(data["allocated_amount"], "600000.00");
        assert_eq!(data["unallocated_amount"], "400000.00");

        // Read back, listed, and hidden from other tenants and outsiders.
        let path = format!("/v1/ar/payments/{}", payment["id"].as_str().unwrap());
        let reader = token_for(&ctx, Fixture::Reader, Some(tenant));
        let (status, shown) = call(&request, "GET", &path, &reader, None, None).await;
        assert_eq!(status, 200, "{shown}");
        assert_eq!(shown["data"], *payment);
        let (status, list) = call(&request, "GET", "/v1/ar/payments", &reader, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(list["data"].as_array().unwrap().len(), 1);
        assert_eq!(list["meta"]["pagination"]["total_items"], 1);
        let (status, _) = call(
            &request,
            "POST",
            "/v1/ar/payments",
            &reader,
            Some(body(&[])),
            None,
        )
        .await;
        assert_eq!(status, 403);
        let other = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let (status, _) = call(&request, "GET", &path, &other, None, None).await;
        assert_eq!(status, 404);
        let outsider = token_for(&ctx, Fixture::Outsider, Some(tenant));
        let (status, _) = call(&request, "GET", "/v1/ar/payments", &outsider, None, None).await;
        assert_eq!(status, 403);
    })
    .await;
}
