use sea_orm::prelude::Decimal;
use tonic::transport::Server;
use zerpto_proto::{
    accounting::v1::{
        accounts_server::AccountsServer, cash_accounts_server::CashAccountsServer,
        credit_cards_server::CreditCardsServer, journal_entries_server::JournalEntriesServer,
        periods_server::PeriodsServer, JournalPostingOutcome, JournalSourceType,
    },
    iam::v1::{authorization_server::AuthorizationServer, tenants_server::TenantsServer},
    invoicing::v1::{
        customer_invoices_server::CustomerInvoicesServer, vendor_bills_server::VendorBillsServer,
    },
    order::v1::purchase_orders_server::PurchaseOrdersServer,
    partner::v1::{customers_server::CustomersServer, vendors_server::VendorsServer},
};

use super::{stub::Stub, Entry};

/// IAM and every peer on 127.0.0.1:18812, running until dropped.
pub struct Stubs {
    stub: Stub,
    server: tokio::task::JoinHandle<()>,
}

impl Stubs {
    pub async fn start() -> Self {
        let stub = Stub::default();
        let addr = "127.0.0.1:18812".parse().unwrap();
        let router = Server::builder()
            .add_service(AuthorizationServer::new(stub.clone()))
            .add_service(TenantsServer::new(stub.clone()))
            .add_service(CustomersServer::new(stub.clone()))
            .add_service(VendorsServer::new(stub.clone()))
            .add_service(PurchaseOrdersServer::new(stub.clone()))
            .add_service(CustomerInvoicesServer::new(stub.clone()))
            .add_service(VendorBillsServer::new(stub.clone()))
            .add_service(AccountsServer::new(stub.clone()))
            .add_service(CashAccountsServer::new(stub.clone()))
            .add_service(CreditCardsServer::new(stub.clone()))
            .add_service(PeriodsServer::new(stub.clone()))
            .add_service(JournalEntriesServer::new(stub.clone()));
        let server = tokio::spawn(async move {
            router.serve(addr).await.unwrap();
        });
        // Lets the server bind before the first call.
        tokio::task::yield_now().await;
        Self { stub, server }
    }

    /// Every peer but authorization answers `unimplemented`.
    pub fn set_peers_down(&self, down: bool) {
        self.stub.0.lock().unwrap().peers_down = down;
    }

    /// Periods are reported closed and journal calls refused with
    /// `PERIOD_CLOSED`.
    pub fn close_period(&self, closed: bool) {
        self.stub.0.lock().unwrap().period_closed = closed;
    }

    /// What `Fixture::Bill` owes.
    #[allow(dead_code)]
    pub fn set_bill_due(&self, due: Decimal) {
        self.stub.0.lock().unwrap().bill_due = due;
    }

    /// Posts of `source` are refused with `outcome` (`None` stops it).
    pub fn refuse_posts(&self, refusal: Option<(JournalSourceType, JournalPostingOutcome)>) {
        self.stub.0.lock().unwrap().refuse_posts =
            refusal.map(|(source, outcome)| (source as i32, outcome));
    }

    /// The next journal call is applied, but the caller gets an error.
    pub fn lose_next_reply(&self) {
        self.stub.0.lock().unwrap().lose_next_reply = true;
    }

    /// Every entry booked, in booking order, with its source.
    pub fn entries(&self) -> Vec<(JournalSourceType, String, Entry)> {
        self.stub
            .0
            .lock()
            .unwrap()
            .entries
            .iter()
            .map(|((source, id), entry)| {
                (
                    JournalSourceType::try_from(*source).unwrap_or(JournalSourceType::Unspecified),
                    id.clone(),
                    entry.clone(),
                )
            })
            .collect()
    }
}

impl Drop for Stubs {
    fn drop(&mut self) {
        self.server.abort();
    }
}
