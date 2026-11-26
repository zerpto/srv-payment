# Zerpto payment service

The payment microservice of Zerpto: money in and out against invoices: customer payments received (AR) and vendor payments made (AP), with their allocations, down payments and voids. Rust on [Loco](https://loco.rs), with
everything shared across services in the `zerpto-core` crate. Agents and
contributors: read [AGENTS.md](AGENTS.md) first.

## REST contract

The API this service implements is specified in
[`contract.openapi/specs/services/payment.yaml`](../contract.openapi/specs/services/payment.yaml).
The spec is the source of truth: change it first, then the code. Every operation
of it is implemented, ported from the monolith (`com.zerpto.api-rs`, `finance`
payments):

| Endpoint | Handler (`src/http/v1/controllers/`) | Permission |
|---|---|---|
| `GET /v1/ar/payments` | `ar_payments/list.rs` | `ar.read`, `ar.manage` |
| `POST /v1/ar/payments` | `ar_payments/create.rs` (`Idempotency-Key`; posted at once) | `ar.manage` |
| `GET /v1/ar/payments/{id}` | `ar_payments/show.rs` | `ar.read`, `ar.manage` |
| `GET /v1/ap/payments` | `ap_payments/list.rs` | `ap.read`, `ap.manage` |
| `POST /v1/ap/payments` | `ap_payments/create.rs` (`Idempotency-Key`; a draft) | `ap.manage` |
| `GET /v1/ap/payments/{id}` | `ap_payments/show.rs` | `ap.read`, `ap.manage` |
| `PATCH /v1/ap/payments/{id}` | `ap_payments/update.rs` (drafts only) | `ap.manage` |
| `POST /v1/ap/payments/{id}/confirm` | `ap_payments/confirm.rs` (`Idempotency-Key`) | `ap.manage` |
| `POST /v1/ap/payments/{id}/cancel` | `ap_payments/cancel.rs` (`Idempotency-Key`) | `ap.manage` |
| `POST /v1/ap/payments/{id}/void` | `ap_payments/void.rs` (`Idempotency-Key`) | `ap.manage` |
| `POST /v1/ap/payments/{id}/allocations` | `ap_payments/allocate.rs` (`Idempotency-Key`) | `ap.manage` |
| `DELETE /v1/ap/payments/{id}/allocations/{invoice_id}` | `ap_payments/remove_allocation.rs` (`204`) | `ap.manage` |

Permission keys are `zerpto.payment.<resource>.<action>`, asked of IAM on every
request (fail closed). Ids: `rcp-` (customer payment) and `apy-` (vendor payment);
`src/http/ids.rs` lists the prefixes of the other services' ids it reads.

### How a change reaches the ledger

Every change that books something (recording a customer payment, confirming,
voiding, allocating or removing an allocation of a vendor payment, applying down
payments) first writes its row and a plan of the journal calls
(`pending_request`) in one transaction, then calls accounting
`JournalEntries/PostJournalEntry` or `ReverseJournalEntry`, keyed by tenant,
source type (`AR_PAYMENT`, `AP_PAYMENT`, `AP_PAYMENT_ALLOCATION`) and source id,
so a repeated call is answered from accounting's record. A lease (60 s) keeps two
attempts apart. When accounting refuses (closed period, missing account), the
entries already booked by the plan are reversed and the change is undone. When
accounting cannot be reached the answer is `503` and the plan stays: the retry,
the next call on the same payment, or the `payment:resume` scheduler task
(`src/tasks/resume_pending.rs`, every minute) finishes it. A finished change
writes its event to the outbox in the same transaction. Code: `src/models/ledger/`.

## Ports

| What | Port | Setting |
|---|---|---|
| HTTP (REST `/v1`, health probes) | `4012` | `PORT` |
| gRPC (service to service) | `5012` | `GRPC_PORT` |

Every Zerpto service has its own pair, so all of them run side by side: Kong
gateway `4000`, then HTTP `400N` and gRPC `500N` for service number N (see the
table in the monorepo README). Peer services are reached through the
`*_GRPC_URL` variables, which default to the peer's gRPC port.

## Run it

```sh
docker compose up -d                       # Postgres, Redis, NATS
cargo loco start --server-and-worker       # HTTP on :4012, gRPC on :5012
curl localhost:4012/_health                # {"ok":true}
```

Health probes are Loco's built-ins: `/_ping` and `/_health` (the process is up) and
`/_readiness` (also pings Postgres, Redis and the cache; `503` when one is down).
They use Loco's plain `{"ok": bool}` body, not the `/v1` envelope.

Needs `protoc` (`brew install protobuf`). Config is in `config/*.yaml` and every
value comes from an env var, so nothing is hard-coded per machine. Put local values
in a `.env` file (copy `.env.example`); it is read at startup and real environment
variables win over it.

| Variable | Used for |
|---|---|
| `DATABASE_URL` | This service's own Postgres database |
| `JWT_SECRET` | Token check; identical in every service |
| `REDIS_URL` | Queue jobs and (production) the idempotency cache |
| `IAM_GRPC_URL` | Permission checks and tenant settings (base currency, time zone) from the IAM service (default `http://localhost:5001`) |
| `PARTNER_GRPC_URL` | Customers and vendors (default `http://localhost:5005`) |
| `ACCOUNTING_GRPC_URL` | Periods, control accounts, cash accounts, credit cards, journal entries (default `http://localhost:5006`) |
| `ORDER_GRPC_URL` | Purchase orders of down payments (default `http://localhost:5009`) |
| `INVOICING_GRPC_URL` | Customer invoices and vendor bills (default `http://localhost:5011`) |
| `EVENTS_ENABLED`, `NATS_URL` | Event streaming (off by default in development) |
| `SENTRY_DSN` | Error reporting (off when empty) |
| `WEB_APP_URL` | CORS origin of the web app |

## Service dependencies

The gRPC contracts live in `contract.proto` (crate `zerpto-proto`, `v0.1.3`, a
`path` dependency in the checked-in manifest (git tag for a release, see the root README, Docker); features `accounting`, `iam`, `invoicing`, `order`,
`partner`, `payment`). Peers are reached through the `*_GRPC_URL` variables
(clients in `src/grpc/peers/`, built by `src/initializers/peers.rs`). A peer that
cannot answer gives `503` (fail closed). Events go through the `zerpto-core`
outbox to NATS (`EVENTS_ENABLED`), subjects `zerpto.payment.<entity>.<event>`,
schemas in `contract.event`. Keep both tables current when a call is added or
removed.

Status: **Wired** means this side makes or serves the call for real, **Stub**
means a placeholder stands in, **Not built** means the code does not exist (the
side is named).

### Services that depend on this service

| Service | Communication | What it needs | Status now |
| --- | --- | --- | --- |
| Invoicing | gRPC `zerpto.payment.v1` `VendorPayments/ApplyDownPayments` (`src/grpc/vendor_payments.rs`) | Bill posting with `apply_down_payments` (`POST /v1/ap/invoices/{id}/confirm`): apply the unapplied down payments of the bill's purchase orders, one answer per (tenant, bill) | Wired here (served). Not built on invoicing's side (no caller) |
| Invoicing | event `zerpto.payment.customer_payment.posted` | Lower `amount_due` of the allocated invoices and move their status | Published here. Not built on invoicing's side (no consumer) |
| Invoicing | events `zerpto.payment.vendor_payment.posted`, `.allocated`, `.allocation_removed`, `.voided` | Lower or restore `amount_due` of the bills (each allocation carries its `allocation_id`) | Published here. Not built on invoicing's side (no consumer) |
| Invoicing | gRPC or event (not decided) | `POST /v1/ar/invoices/{id}/void`, `POST /v1/ap/invoices/{id}/void`: refuse while a payment is allocated to the document | Not built (no contract) |
| Order | event `zerpto.payment.vendor_payment.*` (with `purchase_order_id`) | `down_payment_paid` and `down_payment_balance` on every purchase order response | Published here. Not built on order's side (order returns zero) |
| Accounting | _TBD_ (no contract yet) | Bank statement line matching (`/v1/bank/statements/...`): the AR or AP payment being matched | Not built |

### Services this service depends on

| Affected endpoint | Service needed | Communication | Reason | Status now |
| --- | --- | --- | --- | --- |
| Every `/v1/ar/payments` and `/v1/ap/payments` endpoint | IAM | gRPC `zerpto.iam.v1` `Authorization/Authorize` (through `zerpto-core`) | Permission checks | Wired |
| `POST /v1/ar/payments`; `POST`, `PATCH /v1/ap/payments`; `.../confirm`, `.../void`, `.../allocations`; `ApplyDownPayments` | IAM | gRPC `zerpto.iam.v1` `Tenants/GetTenant` | Base currency (`currency_mismatch`) and time zone (the date of a void or allocation) | Wired |
| `POST /v1/ar/payments` | Partner | gRPC `zerpto.partner.v1` `Customers/GetCustomer` | The customer exists and is active (`unknown_customer`) | Wired |
| `POST /v1/ap/payments`; `PATCH /v1/ap/payments/{id}`; `.../confirm` | Partner | gRPC `zerpto.partner.v1` `Vendors/GetVendor` | The vendor exists and is active (`unknown_vendor`) | Wired |
| `POST /v1/ar/payments` | Invoicing | gRPC `zerpto.invoicing.v1` `CustomerInvoices/BatchGetCustomerInvoices` | The invoices are the customer's, payable, and the allocations fit (`unknown_invoice`, `invoice_not_payable`, `allocation_exceeds_amount_due`) | Wired here. Server not built in `srv.invoicing` |
| `POST`, `PATCH /v1/ap/payments`; `.../confirm`, `.../allocations` | Invoicing | gRPC `zerpto.invoicing.v1` `VendorBills/BatchGetVendorBills` | The bills are posted, of the same vendor, with enough due (`unknown_invoice`, `invoice_not_posted`, `vendor_mismatch`, `exceeds_amount_due`) | Wired here. Server not built in `srv.invoicing` |
| `POST /v1/ar/payments`; `POST`, `PATCH /v1/ap/payments` | Accounting | gRPC `zerpto.accounting.v1` `CashAccounts/BatchGetCashAccounts` | The cash account exists and is active (`unknown_cash_account`) | Wired here. Server status: see `srv.accounting` |
| `POST`, `PATCH /v1/ap/payments`; `.../confirm` | Accounting | gRPC `zerpto.accounting.v1` `CreditCards/BatchGetCreditCards` | The card exists, is active, and the limit holds at confirm (`unknown_credit_card`, `credit_card_archived`, `credit_limit_exceeded`) | Wired here. Server status: see `srv.accounting` |
| `POST /v1/ar/payments`; `.../confirm`, `.../allocations`; `ApplyDownPayments` | Accounting | gRPC `zerpto.accounting.v1` `Periods/GetPeriodForDate`, `Accounts/GetControlAccounts` | Refuse a closed period (`period_closed`); the receivable, unearned, payable and advance accounts (`*_account_missing`) | Wired here. Server status: see `srv.accounting` |
| `POST /v1/ar/payments`; `.../confirm`, `.../void`, `.../allocations`; `DELETE .../allocations/{invoice_id}`; `ApplyDownPayments` | Accounting | gRPC `zerpto.accounting.v1` `JournalEntries/PostJournalEntry`, `ReverseJournalEntry` (idempotent by tenant, source type, source id) | Post or reverse the journal entries | Wired here. Server status: see `srv.accounting` |
| `POST`, `PATCH /v1/ap/payments` (with `purchase_order_id`) | Order | gRPC `zerpto.order.v1` `PurchaseOrders/BatchGetPurchaseOrders` | The purchase order exists and is of the same vendor (`unknown_purchase_order`, `vendor_mismatch`) | Wired here. Server status: see `srv.order` |
| Federated screens (`../federation`) | Partner | REST `GET /v1/partner/customers`, `/v1/partner/vendors` (and `/{id}`), through the host | Party pickers (the large picker reads up to 300 active parties) and names; the vendor line of a vendor payment (contact, tax id, terms, address) | Wired (frontend) |
| Federated screens | Partner | REST `GET /v1/partner/vendors/{id}/bank-accounts`, through the host | The vendor's bank account beside the vendor payment form | Wired (frontend) |
| Federated screens | Order | REST `GET /v1/sales/orders/{id}`, through the host | The sales orders behind a customer payment's invoices (related documents, and the flow bar's Sales order step, which links `/order/sales/{id}`) | Wired (frontend) |
| Federated screens | Fulfillment | REST `GET /v1/sales/deliveries?sales_order_id=`, through the host | The deliveries behind a customer payment's invoices (related documents, and the flow bar's Delivery step, which links `/fulfillment/deliveries/{id}`) | Wired (frontend) |
| Federated screens | Accounting | REST `GET /v1/gl/journal-entries/{id}`, through the host | The journal entry's number on a payment page; its id when it cannot be read | Wired (frontend) |
| Federated screens | Invoicing | REST `GET /v1/ar/invoices`, `/v1/ap/invoices` (and `/{id}`), through the host | Open invoices to apply a payment to; outstanding and overdue of the customer or vendor; invoice numbers, status and totals; the sales orders and deliveries a customer invoice bills; on a vendor payment the bill's vendor invoice number, dates, total and receipts; the flow bar's Invoice or Bill step, which links `/invoicing/invoices/{id}` or `/invoicing/bills/{id}` | Wired (frontend). `amount_due` does not move with payments yet (invoicing consumes no payment event) |
| Federated screens | Accounting | REST `GET /v1/cash/accounts`, `/v1/accounting/credit-cards`, through the host | Account and card pickers and names | Called by the frontend. Not built on accounting's side (no route): the detail page leaves "Paid from" out |
| Federated screens | Order | REST `GET /v1/purchasing/orders?vendor_id=` and `/{id}`, through the host | Purchase order of a down payment; the orders on a vendor payment's bill rows; the flow bar's Order step, which links `/order/purchasing/{id}` | Wired (frontend) |
| Federated screens | Fulfillment | REST `GET /v1/purchasing/receipts/{id}`, through the host | The receipts behind a vendor payment's bills (orders per bill, and the flow bar's Receipt step, which links `/fulfillment/receipts/{id}`); left out without access | Wired (frontend) |
| Federated screens | Reference data | REST `GET /v1/ref/currencies`, through the host | Currency picker | Wired (frontend) |

## The HTTP layer

Every endpoint lives under `src/http/<version>/` in three folders, and the
pieces they use come from `zerpto_core::http`:

```
src/http/v1/
  requests/     what the client sends, with validate()
  response/     what the service returns (DTOs)
  controllers/  handlers: parse, call a model method, render
  routing.rs    which handler answers which path
```

Adding an endpoint, for example `POST /v1/widgets` (names are illustrative):

**1. Response** (`response/widgets.rs`). DTOs derive `TS` for TypeScript
bindings, and ids leave the service in their prefixed form.

```rust
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::ids::ApiIds;

use crate::models::widgets;

#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Widget {
    pub id: String,
    pub name: String,
}

impl From<&widgets::Model> for Widget {
    fn from(widget: &widgets::Model) -> Self {
        Self { id: ApiIds::new(widgets::PREFIX).encode(&widget.id), name: widget.name.clone() }
    }
}
```

**2. Request** (`requests/widgets.rs`). Rules go on the fields with the
`validator` crate, and `ValidatedJson` checks them before the handler runs.
Shared rules (`name`, `code`, `amount`, `tax_id`, `date`) are in
`zerpto_core::validation::rules`; a rule that spans fields is one struct-level
`schema` rule (for example `rules::date_range`). `into_domain()` then trims and
parses the checked body into the value the model takes.

```rust
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateWidgetRequest {
    #[validate(custom(function = "zerpto_core::validation::rules::name"))]
    pub name: String,
}

impl CreateWidgetRequest {
    #[must_use]
    pub fn into_domain(self) -> String {
        self.name.trim().to_string()
    }
}
```

A failed rule never reaches the handler. The client gets a `422` with every
problem listed (see "What the client sees"). Rules that need the database, such
as uniqueness, belong on the model and return a `409`.

**3. Controller** (`controllers/widgets.rs`). Keep it thin: check who is calling,
take the checked body, call the model, render with `json(status, data, meta)`.

```rust
use axum::{extract::State, http::StatusCode};
use loco_rs::prelude::*;
use zerpto_core::{
    helpers::json,
    http::{
        envelope::EmptyMeta, ids::{ApiIds, TENANT}, problem::ApiResult,
        session::CurrentSession,
    },
    validation::ValidatedJson,
};

use crate::{http::v1::{requests::widgets::CreateWidgetRequest, response::widgets::Widget}, models::widgets};

#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    ValidatedJson(body): ValidatedJson<CreateWidgetRequest>,
) -> ApiResult {
    // Asks the IAM service, every time; 403 if not allowed.
    session.require_any(&ctx, &["widgets.manage"]).await?;
    let tenant_id = ApiIds::new(TENANT).require(session.require_tenant()?)?;

    let widget = widgets::Model::create(&ctx.db, tenant_id, body.into_domain()).await?;
    Ok(json(StatusCode::CREATED, Widget::from(&widget), EmptyMeta::default()))
}
```

**4. Route** (`routing.rs`). A route group has one prefix, so add one `Routes`
per controller to the returned list. Keep the `with_request_id` layer so errors
quote the request id.

```rust
Routes::new()
    .prefix("/v1/widgets")
    .add("/", post(widgets::create))
    .layer(from_fn(with_request_id)),
```

Declare each new file in its folder's `mod.rs`; a handler that is not routed
returns 404.

### What the client sees

Success is always `{ "data": ..., "meta": {...} }`. Errors are always
`{ "error": { "message", "request_id" } }`, plus `details` (a list of
`{field, message}`) on a failed validation (`422`); there is no `code` or
`field`, so clients go by the HTTP status. Build errors with `Problem::bad_request`, `unauthorized`, `forbidden`,
`not_found`, `conflict` or `unprocessable`. Any other error (a database failure,
for instance) becomes a generic `500 internal_error`, is logged and goes to
Sentry with the request id.

### Lists and paging

```rust
Query(paging): Query<Paging>,     // ?page=2&per_page=25 (default 25, max 100)
uri: Uri,
// ...
let page = widgets::Model::list(&ctx.db, tenant_id, &paging.resolve()?).await?;
Ok(json(
    StatusCode::OK,
    page.page.iter().map(Widget::from).collect::<Vec<_>>(),
    PageListMeta { pagination: PagePagination::new(&page.meta, &uri) },
))
```

For long or fast-changing lists use `CursorPaging` (`?limit=&cursor=`) and
`CursorListMeta` instead. `meta.pagination` carries `self`, `first`, `prev`,
`next` and `last` links.

### Ids

Inside the service, an id is a plain UUIDv7. Over HTTP it is prefixed:
`wdg-0191a3c2-...`. Encode with `ApiIds::new(PREFIX).encode(&id)`, decode with
`ApiIds::new(PREFIX).require(text)?` (a wrong prefix or a malformed id is a `404`).
Register a new prefix in `zerpto-core`'s `http/ids.rs`; prefixes are unique across
all services.

### Other helpers

- **Create endpoints that must not run twice:** `idempotency::IdempotencyKey`
  (`from_headers`, `recall`, `remember`) (the `Idempotency-Key` header, kept 24 hours).
- **PATCH bodies:** `Nullable<T>` tells a missing field from `null` from a value.
- **Query-string dates and timestamps:** `filters::QueryParam::new(value, name, code).timestamp()` / `.date()`.
- **Money and quantity:** strings, never floats; see `helpers::{format_amount,
  format_price, format_quantity, parse_amount}`.

### Testing an endpoint

Request tests boot the app against the test Postgres (`config/test.yaml`, which
recreates the database on each run). See `tests/requests/health.rs`, which checks the built-in probes:

```rust
request::<App, _, _>(|request, _ctx| async move {
    let response = request.get("/_health").await;
    assert_eq!(response.status_code(), 200);
}).await;
```

Endpoints that need a signed-in caller need a token signed with the test
`JWT_SECRET`, and a stand-in for the IAM service, since permission checks
call it over gRPC.

## More

- [AGENTS.md](AGENTS.md): architecture, rules and every building block (events,
  queue jobs, scheduler, relay, Sentry).
- [Loco documentation](https://loco.rs/docs/)
