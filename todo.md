# Payment: what the screens need that is not served yet

The design (`web.app/src/components/dummy/`, routes `/dummy/payment/` and `/dummy/sales/payments/`) shows more than the
contracts give the screens in `federation/`. This file lists the difference.

- Nothing here is built or faked. A missing item is either left out or shown disabled with a "Soon" badge.
- The file only describes changes. It applies none.
- Contracts: `contract.openapi/specs/services/payment.yaml`, `contract.proto`, `contract.event`.

**Contents:** [1. Missing API](#1-missing-api-in-this-service) · [2. Other services](#2-what-other-services-must-provide) ·
[3. gRPC and events](#3-grpc-and-events) · [4. Shown as "Soon"](#4-what-the-screens-show-as-soon) ·
[5. Left out](#5-left-out-completely) · [6. Decisions](#6-decisions-to-make)

---

## 1. Missing API (in this service)

Owner of every row: the payment service and `contract.openapi`, unless noted.

### Needed to make a screen work

| # | Missing | Effect today |
|---|---|---|
| 1 | Approval: a `pending_approval` status, `POST /v1/ap/payments/{id}/submit`, and approve and reject calls | The dummy has a "Pending approval" tab and a "Submit for approval" button over 10,000,000. Today the payment is posted directly and the form only shows a warning. Approval may belong to a separate workflow service (decision 2). |
| 2 | Customer payment status, draft, `PATCH`, `cancel`, `void` on `/v1/ar/payments` | A customer payment is posted when recorded. It has no draft, no edit page and no void. The view shows it as posted, and the edit route explains why. |
| 3 | Files on a payment: `GET/POST/DELETE /v1/ar/payments/{id}/attachments` and `/v1/ap/payments/{id}/attachments` | The dummy has a shelf for proof of transfer. The Files card is shown as "Soon". |
| 4 | Remittance: `POST /v1/ap/payments/{id}/remittance`, and a `remitted_at` field | The "Send remittance" button and the "Remitted" pill are not live. Needs relay to send the email. |
| 5 | Download PDF of a customer payment | The button is shown as "Soon". |

### Fields the forms and views show

| # | Missing | Where |
|---|---|---|
| 6 | Payment number (`number`, for example `PAY-0042`) on `ArPayment` and `ApPayment` | The dummy leads every list row and page with it. Today only the `rcp-` and `apy-` id exists, so the list leads with the date. |
| 7 | `notes` on the input and the payment | The Notes card is left out. |
| 8 | `posted_at`, so "paid on" and the time | The view shows only the payment date. |
| 9 | Destination account: the vendor bank account the money was sent to | The AP view's "To" line. |
| 10 | `created_by`, `updated_by`, `approved_by` | "Entered by", "Approved by" and the Activity card. |
| 11 | On each allocation: the bill's `amount_due_before` and `amount_due_after` | The dummy shows what earlier payments already covered ("Paid before"). The screen shows the bill's current `amount_due` instead, and the "Paid before" column is left out. |

### Lists

| # | Missing | Effect today |
|---|---|---|
| 12 | Search: `q=` on `GET /v1/ar/payments` and `GET /v1/ap/payments` (reference, number, party name, document numbers) | The search box only looks through the pages already loaded. |
| 13 | Counts per status in one call (`meta.counts`) | The AP status tabs make one extra `per_page=1` call per status, five calls per filter change. |
| 14 | More `sort` values: amount, number | Only `payment_date` is known to sort. |
| 15 | `method` filter on `GET /v1/ar/payments` | The method tabs of the customer list are not live. |
| 16 | Invoice and bill numbers, and the party name, on each row (`?include=` or fields on the payment) | Each list row reads its invoice or bill numbers and its party one by one from other services. |

---

## 2. What other services must provide

Described only. None of it is applied here. The accounting and invoicing rows come from reading their source.

| Service | Needs |
|---|---|
| **accounting** | `GET /v1/cash/accounts` and `GET /v1/accounting/credit-cards` have no route. Without them "Paid from" and "Deposit to" stay empty and the form cannot be submitted. Also the gRPC services `CashAccounts`, `CreditCards` and `JournalEntries` (see section 3). |
| **invoicing** | `amount_due` must move when a payment is posted: invoicing consumes no payment event yet. The gRPC services `CustomerInvoices` and `VendorBills`, which payment calls to check and allocate. An open-only list in one call (`GET /v1/ap/invoices?vendor_id=&status=posted,partially_paid`), and outstanding and overdue per party. The `/v1/reports/*` summaries are not served, so the screens add them up from the open invoice list. |
| **order** | Open-order counts and the last purchase per partner (`/v1/sales/customer-summaries`, `/v1/purchasing/vendor-summaries`). |
| **partner** | A `q` search with ranking: the pickers read the first 300 active parties. The vendor's primary bank account in the list response would save a call. |
| **quotation** | Routes for a quotation by id. Without them the Quotation step of both flow bars is shown as unavailable. |
| **fulfillment** | `GET /v1/sales/deliveries/{id}` is in the contract but not routed. The screens find a delivery through its sales order (`?sales_order_id=`), so a delivery without a known order cannot be shown. |
| **iam / host** | A route agreement for links between extensions: the flow bar already links to the invoicing, order and fulfillment pages by their routes (`chainPaths` in `remote/router.ts`). A decision that an extension may call other services' REST (the screens already read partner, invoicing, accounting, order, fulfillment and reference-data). `requires.services` in `manifest.yaml` is empty and should list them. |
| **approvals owner** | The approval request and decision (decision 2). |
| **audit** | `GET /v1/audit/activities?subject_id=apy-…` for the Activity card. There is no audit service yet, and its contract covers customers and vendors only. |

---

## 3. gRPC and events

**gRPC.** The screens use REST, so they need none. Payment itself calls these services over gRPC, and none is served yet:

| Service | Calls | Owner |
|---|---|---|
| `CashAccounts`, `CreditCards`, `JournalEntries` | Check the account or card, post and reverse the journal | accounting |
| `CustomerInvoices`, `VendorBills` | Check and allocate to documents | invoicing |

One optional change: payment could return `vendor_name` and `invoice_numbers` itself (row 16). It already reads partner
and invoicing by gRPC. Owner: payment service. Not needed while the UI reads them.

**Events.** The five payment events exist. Missing:

| Event | Why | Owner |
|---|---|---|
| `vendor_payment.submitted`, `.approved`, `.rejected` | Once approval exists (row 1) | payment and `contract.event` |
| Remittance sent | The Activity card | payment and `contract.event` |
| Payment events consumed by invoicing | `amount_due` and status move after a payment | invoicing |

---

## 4. What the screens show as "Soon"

These items carry a "Soon" (Indonesian: "Segera") badge from `federation/remote/components/soon.tsx`. The texts are
under `soon` in `messages.ts`.

| Item | Where | Waiting for |
|---|---|---|
| The Quotation step of the customer and vendor flow bars. It carries the badge and a hover hint, and is dimmed | View pages, a vendor payment draft, and new from an invoice or bill | Quotation routes by id (section 2) |
| "Send remittance" button | Vendor payment view (posted) | Row 4 |
| Files card | New, edit and view pages | Row 3 |
| Activity card | View pages | The audit service and row 10 |
| "Over 10,000,000 will need approval" note on the amount figure | Vendor payment form, IDR only | Row 1 |
| Download PDF | Customer payment view | Row 5 |

---

## 5. Left out completely

These are not shown at all:

- Filter tab **Pending approval** (no status, and the segmented control cannot draw a disabled tab). Row 1.
- **Payment number** column (row 6), **Notes** card (row 7), **Remitted** pill (row 4), **Paid before** column (row 11).
- **Paid on** time and **To** account (rows 8 and 9), **Entered by** and **Approved by** (row 10).
- **Save draft** on a customer payment (row 2) and the customer edit page.
- **Duplicate** in the menu: it does nothing in the dummy either.
- Figures in the party pickers: Outstanding, Overdue, Open orders. One call per option is too heavy. The line under the
  picker does show outstanding and overdue, read from invoicing.
- The dummy's **giro** method, its approval limit and its fixed currency. The contract has no giro, and the real form has a
  currency picker.

Candidates for `@zerpto/ui`, to report to the web.ui owner:

1. A `soon` or `disabled` flag on a flow bar step, with a small badge and a tooltip.
2. A `disabled` option on the segmented control.
3. A shared Soon badge and disabled-with-badge button, so every extension marks it the same way.
4. Server-side search (`onSearch`, `loading`) on the party picker. Today the list is read once.
5. The sticky Save and Cancel bar, and the allocation table with "Allocate oldest first".

---

## 6. Decisions to make

| # | Question | Current state | Recommendation |
|---|---|---|---|
| 1 | May an extension call another service's REST API through `apiFetch`? | The code does, read only: partner, invoicing, accounting, order, fulfillment, reference-data. | Yes. List the services in `requires.services` of the manifest. |
| 2 | Where does approval live: in payment, or in a separate approvals service? | Not built. A payment over the limit is posted directly, and the form only warns. | A shared approvals service. Payment holds `pending_approval` and reacts to the decision. The 10,000,000 limit is a dummy constant and should become a tenant setting. |
| 3 | Should customer payments have drafts? | No. They are posted when recorded. | No, because the money is already received. Allow void instead. |
| 4 | How does the new form take its source? | `?bill=` for vendor payments and `?invoice=` for customer payments. Editing a draft keeps only the bills it was made for, so adding a bill means a new payment. | Keep. |
| 5 | The card source (`paid_via.credit_card_id`) is in the contract but not in the dummy. | The form keeps it as a switch in the side panel. | Keep. |
| 6 | Which currency does the form use? | It defaults to the first active cash account's currency, and locks it on edit and when created from a source. | Keep. |
| 7 | The credit limit is in the base currency, which the screens do not know. | It shows as a plain number labelled "base currency". | Have IAM return the base currency, then format it properly. |
