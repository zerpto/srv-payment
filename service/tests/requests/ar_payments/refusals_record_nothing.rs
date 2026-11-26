use loco_rs::testing::prelude::*;
use serde_json::Value;
use serial_test::serial;
use uuid::Uuid;
use zerpto_payment::app::App;

use super::body::body;
use crate::requests::support::{call, outbox_events, token_for, Fixture, Stubs};

#[tokio::test]
#[serial]
async fn refusals_record_nothing() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let post = |payload: Value| {
            let request = &request;
            let token = token.clone();
            async move {
                call(
                    request,
                    "POST",
                    "/v1/ar/payments",
                    &token,
                    Some(payload),
                    None,
                )
                .await
            }
        };
        let code = |resp: &Value| {
            resp["error"]["code"]
                .as_str()
                .unwrap_or_default()
                .to_string()
        };

        let (status, resp) = post(body(&[(Fixture::Invoice, "1000000.01")])).await;
        assert_eq!(
            (status, code(&resp)),
            (422, "allocation_exceeds_amount".into())
        );

        let mut payload = body(&[]);
        payload["amount"] = "2000000.00".into();
        let (status, resp) = post({
            let mut p = body(&[(Fixture::Invoice, "1500000.00")]);
            p["amount"] = "2000000.00".into();
            p
        })
        .await;
        assert_eq!(
            (status, code(&resp)),
            (422, "allocation_exceeds_amount_due".into())
        );

        let (status, resp) = post(body(&[(Fixture::OtherCustomersInvoice, "10")])).await;
        assert_eq!((status, code(&resp)), (422, "unknown_invoice".into()));
        let (status, resp) = post(body(&[(Fixture::DraftInvoice, "10")])).await;
        assert_eq!((status, code(&resp)), (422, "invoice_not_payable".into()));

        payload["customer_id"] = Fixture::ArchivedCustomer.id().into();
        let (status, resp) = post(payload.clone()).await;
        assert_eq!((status, code(&resp)), (422, "unknown_customer".into()));

        let mut usd = body(&[]);
        usd["currency"] = "USD".into();
        let (status, resp) = post(usd).await;
        assert_eq!((status, code(&resp)), (422, "currency_mismatch".into()));

        let mut archived = body(&[]);
        archived["cash_account_id"] = Fixture::ArchivedCashAccount.id().into();
        let (status, resp) = post(archived).await;
        assert_eq!((status, code(&resp)), (422, "unknown_cash_account".into()));

        let mut bad = body(&[]);
        bad["amount"] = "-1".into();
        let (status, resp) = post(bad).await;
        assert_eq!((status, code(&resp)), (400, "invalid_amount".into()));

        stubs.close_period(true);
        let (status, resp) = post(body(&[])).await;
        assert_eq!((status, code(&resp)), (422, "period_closed".into()));
        stubs.close_period(false);

        // A peer that cannot answer refuses the request (fail closed).
        stubs.set_peers_down(true);
        let (status, resp) = post(body(&[])).await;
        assert_eq!(status, 503, "{resp}");
        stubs.set_peers_down(false);

        assert!(stubs.entries().is_empty());
        assert!(outbox_events(&ctx, tenant).await.is_empty());
        let (_, list) = call(&request, "GET", "/v1/ar/payments", &token, None, None).await;
        assert_eq!(list["data"].as_array().unwrap().len(), 0);
    })
    .await;
}
