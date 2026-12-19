use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_payment::app::App;
use zerpto_proto::accounting::v1::JournalSourceType;

use super::body::{body, draft, uuid_of};
use crate::requests::support::{call, message, outbox_events, token_for, Fixture, Stubs};

#[tokio::test]
#[serial]
async fn confirming_books_and_publishes_the_event() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let path = draft(
            &request,
            &token,
            body(
                "2000000.00",
                &[
                    (Fixture::Bill, "1000000.00"),
                    (Fixture::SecondBill, "500000.00"),
                ],
            ),
        )
        .await;

        let (status, posted) = call(
            &request,
            "POST",
            &format!("{path}/confirm"),
            &token,
            None,
            Some("c-1"),
        )
        .await;
        assert_eq!(status, 200, "{posted}");
        assert_eq!(posted["data"]["status"], "posted");
        assert_eq!(posted["data"]["unallocated_amount"], "500000.00");

        // One entry per allocation (Dr AP, Cr advances), then the payment's
        // own (Dr advances, Cr cash).
        let entries = stubs.entries();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].0, JournalSourceType::ApPaymentAllocation);
        assert_eq!(entries[1].0, JournalSourceType::ApPaymentAllocation);
        assert_eq!(entries[2].0, JournalSourceType::ApPayment);
        assert_eq!(entries[2].1, uuid_of(&path));
        let own = &entries[2].2.request.lines;
        assert_eq!(own[0].account_id, Fixture::Advance.id());
        assert_eq!(own[0].debit, "2000000.00");
        assert_eq!(own[1].account_id, Fixture::CashLedger.id());
        assert_eq!(own[1].credit, "2000000.00");
        let first = &entries[0].2.request.lines;
        assert_eq!(first[0].account_id, Fixture::Payable.id());
        assert_eq!(first[1].account_id, Fixture::Advance.id());
        assert_eq!(
            posted["data"]["journal_entry_id"],
            format!("jen-{}", entries[2].2.journal_entry_id)
        );

        let events = outbox_events(&ctx, tenant).await;
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].0, "zerpto.payment.vendor_payment.posted");
        let data = &events[0].1["data"];
        assert_eq!(data["payment_id"], uuid_of(&path));
        assert_eq!(data["method"], "bank_transfer");
        assert_eq!(data["credit_card_id"], serde_json::Value::Null);
        assert_eq!(
            data["journal_entry_id"],
            entries[2].2.journal_entry_id.to_string()
        );
        let allocations = data["allocations"].as_array().unwrap();
        assert_eq!(allocations.len(), 2);
        assert_eq!(
            allocations[0]["invoice_id"],
            Fixture::Bill.uuid().to_string()
        );
        assert_eq!(allocations[0]["allocation_id"], entries[0].1);
        assert_eq!(
            allocations[0]["journal_entry_id"],
            entries[0].2.journal_entry_id.to_string()
        );
        assert_eq!(data["allocated_amount"], "1500000.00");
        assert_eq!(data["unallocated_amount"], "500000.00");

        // The same key again answers the payment as it is; confirming again
        // books nothing new.
        let (status, again) = call(
            &request,
            "POST",
            &format!("{path}/confirm"),
            &token,
            None,
            Some("c-1"),
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(again["data"], posted["data"]);
        let (status, _) = call(
            &request,
            "POST",
            &format!("{path}/confirm"),
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(stubs.entries().len(), 3);
        assert_eq!(outbox_events(&ctx, tenant).await.len(), 1);

        let (status, resp) = call(
            &request,
            "POST",
            &format!("{path}/cancel"),
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(
            (status, message(&resp)),
            (409, "Only a draft payment can be cancelled.".to_string())
        );
        let (_, list) = call(
            &request,
            "GET",
            "/v1/ap/payments?has_unallocated=true&status=posted",
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(list["data"].as_array().unwrap().len(), 1);
    })
    .await;
}
