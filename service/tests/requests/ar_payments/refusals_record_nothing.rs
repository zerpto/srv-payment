use loco_rs::testing::prelude::*;
use serde_json::Value;
use serial_test::serial;
use uuid::Uuid;
use zerpto_payment::app::App;

use super::body::body;
use crate::requests::support::{call, message, outbox_events, token_for, Fixture, Stubs};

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

        let (status, resp) = post(body(&[(Fixture::Invoice, "1000000.01")])).await;
        assert_eq!(
            (status, message(&resp)),
            (
                422,
                "The allocations add up to more than the payment.".to_string()
            )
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
            (status, message(&resp)),
            (
                422,
                "An allocation is more than the invoice still owes.".to_string()
            )
        );

        let (status, resp) = post(body(&[(Fixture::OtherCustomersInvoice, "10")])).await;
        assert_eq!(
            (status, message(&resp)),
            (
                422,
                "An invoice does not exist or belongs to another customer.".to_string()
            )
        );
        let (status, resp) = post(body(&[(Fixture::DraftInvoice, "10")])).await;
        assert_eq!(
            (status, message(&resp)),
            (
                422,
                "Only a posted invoice that is not paid yet takes payments.".to_string()
            )
        );

        payload["customer_id"] = Fixture::ArchivedCustomer.id().into();
        let (status, resp) = post(payload.clone()).await;
        assert_eq!(
            (status, message(&resp)),
            (422, "This customer does not exist.".to_string())
        );

        let mut usd = body(&[]);
        usd["currency"] = "USD".into();
        let (status, resp) = post(usd).await;
        assert_eq!(
            (status, message(&resp)),
            (
                422,
                "Payments must be in the tenant's base currency.".to_string()
            )
        );

        let mut archived = body(&[]);
        archived["cash_account_id"] = Fixture::ArchivedCashAccount.id().into();
        let (status, resp) = post(archived).await;
        assert_eq!(
            (status, message(&resp)),
            (
                422,
                "The cash account must be active, with a ledger account that accepts postings."
                    .to_string()
            )
        );

        let mut bad = body(&[]);
        bad["amount"] = "-1".into();
        let (status, resp) = post(bad).await;
        assert_eq!(
            (status, message(&resp)),
            (
                400,
                "`amount` must be a decimal above zero with at most two decimals.".to_string()
            )
        );

        stubs.close_period(true);
        let (status, resp) = post(body(&[])).await;
        assert_eq!(
            (status, message(&resp)),
            (422, "The period of the date to book is closed.".to_string())
        );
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
