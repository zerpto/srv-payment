//! The API id prefixes this service reads and writes.
//!
//! `zerpto-core` registers none: a prefix belongs to the owning service, and
//! the list of all prefixes (checked for collisions across services) is kept in
//! the `contract.openapi` project. gRPC and events carry the plain UUID.

use zerpto_core::http::ids::ApiIds;

/// A customer payment (AR), owned here.
pub const AR_PAYMENT: &str = "rcp";
/// A vendor payment (AP), owned here.
pub const AP_PAYMENT: &str = "apy";
/// A tenant, owned by IAM. Payment only reads it from the token.
pub const TENANT: &str = "ten";
/// A customer, owned by partner.
pub const CUSTOMER: &str = "cus";
/// A vendor, owned by partner.
pub const VENDOR: &str = "vnd";
/// A customer invoice, owned by invoicing.
pub const AR_INVOICE: &str = "inv";
/// A vendor bill, owned by invoicing.
pub const AP_INVOICE: &str = "bil";
/// A purchase order, owned by order.
pub const PURCHASE_ORDER: &str = "po";
/// A cash account, owned by accounting.
pub const CASH_ACCOUNT: &str = "cash";
/// A company credit card, owned by accounting.
pub const CREDIT_CARD: &str = "cc";
/// A journal entry, owned by accounting.
pub const JOURNAL_ENTRY: &str = "jen";

/// The ids with `prefix`: `<prefix>-<uuid>`.
#[must_use]
pub const fn ids(prefix: &'static str) -> ApiIds<'static> {
    ApiIds::new(prefix)
}
