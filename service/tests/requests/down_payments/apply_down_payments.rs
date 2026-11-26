use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use tonic::{Code, Request};
use uuid::Uuid;
use zerpto_payment::{app::App, grpc::vendor_payments::VendorPaymentsService};
use zerpto_proto::payment::v1::{
    vendor_payments_server::VendorPayments, ApplyDownPaymentsRequest, DownPaymentOutcome,
};

use crate::requests::{
    ap_payments::body::{body, draft},
    support::{call, outbox_events, token_for, Fixture, Stubs},
};

fn ask(tenant: Uuid, bill: Fixture, amount: &str) -> Request<ApplyDownPaymentsRequest> {
    Request::new(ApplyDownPaymentsRequest {
        tenant_id: tenant.to_string(),
        ap_invoice_id: bill.uuid().to_string(),
        vendor_id: Fixture::Vendor.uuid().to_string(),
        purchase_order_ids: vec![Fixture::PurchaseOrder.uuid().to_string()],
        amount: amount.to_string(),
        currency: "IDR".to_string(),
        date: "2026-11-02".to_string(),
    })
}

#[tokio::test]
#[serial]
async fn down_payments_are_applied_oldest_first_and_once() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let mut paths = Vec::new();
        for amount in ["300000.00", "500000.00"] {
            let mut payload = body(amount, &[]);
            payload["purchase_order_id"] = Fixture::PurchaseOrder.id().into();
            let path = draft(&request, &token, payload).await;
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
            paths.push(path);
        }
        let service = VendorPaymentsService::new(ctx.clone());

        let reply = service
            .apply_down_payments(ask(tenant, Fixture::Bill, "600000.00"))
            .await
            .unwrap()
            .into_inner();
        assert_eq!(reply.outcome(), DownPaymentOutcome::Applied);
        assert_eq!(reply.applied_amount, "600000.00");
        assert!(!reply.replayed);
        assert_eq!(reply.allocations.len(), 2);
        assert_eq!(reply.allocations[0].amount, "300000.00");
        assert_eq!(reply.allocations[1].amount, "300000.00");

        let (_, second) = call(&request, "GET", &paths[1], &token, None, None).await;
        assert_eq!(second["data"]["unallocated_amount"], "200000.00");
        let events = outbox_events(&ctx, tenant).await;
        let allocated: Vec<_> = events
            .iter()
            .filter(|(subject, _)| subject == "zerpto.payment.vendor_payment.allocated")
            .collect();
        assert_eq!(allocated.len(), 2);
        assert_eq!(allocated[0].1["data"]["cause"], "down_payment");
        assert_eq!(allocated[0].1["data"]["allocated_on"], "2026-11-02");
        assert_eq!(
            allocated[0].1["data"]["allocations"][0]["journal_entry_id"],
            json!(reply.allocations[0].journal_entry_id)
        );

        // Asked again: the first answer, replayed, nothing new booked.
        let entries = stubs.entries().len();
        let again = service
            .apply_down_payments(ask(tenant, Fixture::Bill, "600000.00"))
            .await
            .unwrap()
            .into_inner();
        assert!(again.replayed);
        assert_eq!(again.applied_amount, "600000.00");
        assert_eq!(stubs.entries().len(), entries);

        // A closed period applies nothing and records nothing.
        stubs.close_period(true);
        let closed = service
            .apply_down_payments(ask(tenant, Fixture::SecondBill, "100000.00"))
            .await
            .unwrap()
            .into_inner();
        assert_eq!(closed.outcome(), DownPaymentOutcome::PeriodClosed);
        stubs.close_period(false);
        let applied = service
            .apply_down_payments(ask(tenant, Fixture::SecondBill, "500000.00"))
            .await
            .unwrap()
            .into_inner();
        assert_eq!(applied.applied_amount, "200000.00");

        let mut usd = ask(tenant, Fixture::DraftBill, "1.00");
        usd.get_mut().currency = "USD".to_string();
        let reply = service.apply_down_payments(usd).await.unwrap().into_inner();
        assert_eq!(reply.outcome(), DownPaymentOutcome::CurrencyMismatch);

        let mut bad = ask(tenant, Fixture::DraftBill, "1.00");
        bad.get_mut().amount = "0".to_string();
        let status = service.apply_down_payments(bad).await.unwrap_err();
        assert_eq!(status.code(), Code::InvalidArgument);

        stubs.set_peers_down(true);
        let status = service
            .apply_down_payments(ask(tenant, Fixture::OtherVendorsBill, "1.00"))
            .await
            .unwrap_err();
        assert_eq!(status.code(), Code::Unavailable);
    })
    .await;
}
