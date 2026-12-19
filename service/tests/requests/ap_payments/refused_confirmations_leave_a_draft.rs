use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_payment::app::App;
use zerpto_proto::accounting::v1::{JournalPostingOutcome, JournalSourceType};

use super::body::{body, draft};
use crate::requests::support::{call, message, outbox_events, token_for, Fixture, Stubs};

#[tokio::test]
#[serial]
async fn refused_confirmations_leave_a_draft() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let path = draft(
            &request,
            &token,
            body("1000000.00", &[(Fixture::Bill, "600000.00")]),
        )
        .await;
        let confirm = format!("{path}/confirm");

        // The allocation is booked, then the payment's own entry refused:
        // the allocation is reversed and the payment stays a draft.
        stubs.refuse_posts(Some((
            JournalSourceType::ApPayment,
            JournalPostingOutcome::PeriodClosed,
        )));
        let (status, resp) = call(&request, "POST", &confirm, &token, None, None).await;
        assert_eq!(
            (status, message(&resp)),
            (422, "The period of the date to book is closed.".to_string())
        );
        let entries = stubs.entries();
        assert_eq!(entries.len(), 1);
        assert!(entries[0].2.reversal_entry_id.is_some());
        let (_, shown) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(shown["data"]["status"], "draft");
        assert_eq!(shown["data"]["unallocated_amount"], "400000.00");

        // Confirming again books the allocation under a new id.
        stubs.refuse_posts(None);
        let (status, resp) = call(&request, "POST", &confirm, &token, None, None).await;
        assert_eq!(status, 200, "{resp}");
        let entries = stubs.entries();
        assert_eq!(entries.len(), 3);
        assert_ne!(entries[0].1, entries[1].1);
        assert_eq!(outbox_events(&ctx, tenant).await.len(), 1);

        // Card over its limit (1,000,000 owed of 1,500,000), and bills that
        // cannot take the money.
        let mut card = body("600000.00", &[]);
        card["paid_via"] = json!({ "credit_card_id": Fixture::CreditCard.id() });
        let card = draft(&request, &token, card).await;
        let (status, resp) = call(
            &request,
            "POST",
            &format!("{card}/confirm"),
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(
            (status, message(&resp)),
            (
                422,
                "Posting this payment would put the credit card over its limit.".to_string()
            )
        );
        let over = draft(
            &request,
            &token,
            body("1000000.00", &[(Fixture::SecondBill, "600000.00")]),
        )
        .await;
        let (status, resp) = call(
            &request,
            "POST",
            &format!("{over}/confirm"),
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(
            (status, message(&resp)),
            (
                422,
                "An allocation is more than the bill still owes.".to_string()
            )
        );
        let unposted = draft(
            &request,
            &token,
            body("1000000.00", &[(Fixture::DraftBill, "1.00")]),
        )
        .await;
        let (status, resp) = call(
            &request,
            "POST",
            &format!("{unposted}/confirm"),
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(
            (status, message(&resp)),
            (
                409,
                "Only a posted bill that is not paid yet takes payments.".to_string()
            )
        );

        // A lost answer is finished by the same call again.
        let lost = draft(&request, &token, body("100000.00", &[])).await;
        stubs.lose_next_reply();
        let (status, _) = call(
            &request,
            "POST",
            &format!("{lost}/confirm"),
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 503);
        let (status, resp) = call(
            &request,
            "POST",
            &format!("{lost}/confirm"),
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["status"], "posted");
        assert_eq!(stubs.entries().len(), 4);
        assert_eq!(outbox_events(&ctx, tenant).await.len(), 2);
    })
    .await;
}
