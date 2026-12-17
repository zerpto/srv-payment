//! What this service asks of its peers over gRPC.
//!
//! Every call fails closed with `503` when the peer cannot answer,
//! `unimplemented` included. Never call one while a database transaction is
//! open: ask first and pass the answer in.
//!
//! - IAM (`zerpto.iam.v1`): `tenant` (base currency, timezone). Permissions
//!   are asked through `zerpto_core` (`CurrentSession::require_any`).
//! - Partner (`zerpto.partner.v1`): `customer_active`, `vendor_active`.
//! - Order (`zerpto.order.v1`): `purchase_order_vendors`.
//! - Invoicing (`zerpto.invoicing.v1`): `customer_invoices`, `vendor_bills`.
//! - Accounting (`zerpto.accounting.v1`): `cash_account`, `credit_card`,
//!   `control_accounts`, `period_closed`, `post_journal_entry`,
//!   `reverse_journal_entry`.

mod cash_account;
mod control_accounts;
mod credit_card;
mod customer_active;
mod customer_invoices;
mod peer;
mod peer_cash_account;
mod peer_clients;
mod peer_credit_card;
mod peer_invoice;
mod peer_settings;
mod period_closed;
mod post_journal_entry;
mod purchase_order_vendors;
mod reverse_journal_entry;
mod tenant;
mod tenant_settings;
mod vendor_active;
mod vendor_bills;

pub use cash_account::cash_account;
pub use control_accounts::{control_accounts, ControlAccounts};
pub use credit_card::credit_card;
pub use customer_active::customer_active;
pub use customer_invoices::customer_invoices;
pub use peer::Peer;
pub use peer_cash_account::PeerCashAccount;
pub use peer_clients::PeerClients;
pub use peer_credit_card::PeerCreditCard;
pub use peer_invoice::PeerInvoice;
pub use peer_settings::PeerSettings;
pub use period_closed::period_closed;
pub use post_journal_entry::post_journal_entry;
pub use purchase_order_vendors::purchase_order_vendors;
pub use reverse_journal_entry::reverse_journal_entry;
pub use tenant::tenant;
pub use tenant_settings::TenantSettings;
pub use vendor_active::vendor_active;
pub use vendor_bills::vendor_bills;
