use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_payment::app::App;

use super::body::body;
use crate::requests::support::{call, outbox_events, token_for, Fixture, Stubs};

#[tokio::test]
#[serial]
async fn a_lost_reply_is_recovered_by_a_retry() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let payload = body(&[(Fixture::Invoice, "1000000.00")]);

        stubs.lose_next_reply();
        let (status, _) = call(
            &request,
            "POST",
            "/v1/ar/payments",
            &token,
            Some(payload.clone()),
            Some("receipt-1"),
        )
        .await;
        assert_eq!(status, 503);
        // Booked in accounting, still `posting` here: not shown, no event.
        assert_eq!(stubs.entries().len(), 1);
        let (_, list) = call(&request, "GET", "/v1/ar/payments", &token, None, None).await;
        assert_eq!(list["data"].as_array().unwrap().len(), 0);
        assert!(outbox_events(&ctx, tenant).await.is_empty());

        let (status, resp) = call(
            &request,
            "POST",
            "/v1/ar/payments",
            &token,
            Some(payload),
            Some("receipt-1"),
        )
        .await;
        assert_eq!(status, 201, "{resp}");
        assert_eq!(
            resp["data"]["journal_entry_id"],
            format!("jen-{}", stubs.entries()[0].2.journal_entry_id)
        );
        assert_eq!(stubs.entries().len(), 1);
        assert_eq!(outbox_events(&ctx, tenant).await.len(), 1);
        let (_, list) = call(&request, "GET", "/v1/ar/payments", &token, None, None).await;
        assert_eq!(list["data"].as_array().unwrap().len(), 1);
    })
    .await;
}
