import type { ExtensionApiFetch } from "@zerpto/ui/extension";
import { type ApiResult, type Listed, send } from "./result";
import type {
  AllocationInput,
  ApPayment,
  ApPaymentInput,
  ApPaymentUpdate,
  ArPayment,
  ArPaymentInput,
  CashAccount,
  CreditCard,
  Currency,
  Delivery,
  Invoice,
  JournalEntry,
  Ledger,
  Pagination,
  Party,
  Payment,
  PaymentFilters,
  PurchaseOrder,
  Receipt,
  SalesOrder,
  VendorBankAccount,
} from "./types";

/** `/v1/ar/payments` or `/v1/ap/payments`. */
export function paymentsPath(ledger: Ledger) {
  return `/v1/${ledger}/payments`;
}

/** The invoices a payment of `ledger` settles: `/v1/ar/invoices` or `/v1/ap/invoices` (invoicing). */
function invoicesPath(ledger: Ledger) {
  return `/v1/${ledger}/invoices`;
}

/** Customers pay AR invoices, vendors are paid for AP bills (partner). */
function partiesPath(ledger: Ledger) {
  return ledger === "ar" ? "/v1/partner/customers" : "/v1/partner/vendors";
}

const JSON_HEADERS = { "Content-Type": "application/json" };

type PageOf<T> = Listed<T, { pagination: Pagination }>;

/** The `id` of a path segment, escaped. */
const seg = encodeURIComponent;

/**
 * The calls of the payment screens, over the host's `apiFetch` (which adds and renews the access
 * token: this code never sees it). Typed by hand from the spec; to be replaced by `@zerpto/sdk`.
 * The lookups (parties, invoices, cash accounts, cards, orders, receipts, currencies) read other
 * services' public APIs; they are listed in `../service/README.md` under Service dependencies.
 */
export function createClient(apiFetch: ExtensionApiFetch) {
  /** One resource, with the `{ data, meta }` unwrapped. */
  async function one<T>(path: string, init?: RequestInit): Promise<ApiResult<T>> {
    const answer = await send<{ data: T }>(apiFetch, path, init);
    return answer.ok ? { ok: true, data: answer.data.data } : answer;
  }

  /** Every page of a page-numbered list, up to `limit` pages of 100 (pickers and open invoices). */
  async function all<T>(path: string, query: URLSearchParams, signal?: AbortSignal, limit = 10) {
    const rows: T[] = [];
    for (let page = 1; page <= limit; page += 1) {
      query.set("page", String(page));
      query.set("per_page", "100");
      const result = await send<PageOf<T>>(apiFetch, `${path}?${query}`, { signal });
      if (!result.ok) return result;
      rows.push(...result.data.data);
      if (page >= result.data.meta.pagination.total_pages) break;
    }
    return { ok: true as const, data: rows };
  }

  return {
    /** GET /v1/{ledger}/payments: one page, newest first. */
    list(
      ledger: Ledger,
      filters: PaymentFilters,
      page: number,
      perPage: number,
      signal?: AbortSignal,
    ): Promise<ApiResult<PageOf<Payment>>> {
      const query = new URLSearchParams({ page: String(page), per_page: String(perPage) });
      if (filters.partyId)
        query.set(ledger === "ar" ? "customer_id" : "vendor_id", filters.partyId);
      if (ledger === "ap" && filters.hasUnallocated) query.set("has_unallocated", "true");
      if (ledger === "ap" && filters.status) query.set("status", filters.status);
      if (filters.sort) query.set("sort", filters.sort);
      return send(apiFetch, `${paymentsPath(ledger)}?${query}`, { signal });
    },

    /** GET /v1/ar/payments/{id}. */
    arPayment(id: string, signal?: AbortSignal): Promise<ApiResult<ArPayment>> {
      return one<ArPayment>(`${paymentsPath("ar")}/${seg(id)}`, { signal });
    },

    /** GET /v1/ap/payments/{id}. */
    apPayment(id: string, signal?: AbortSignal): Promise<ApiResult<ApPayment>> {
      return one<ApPayment>(`${paymentsPath("ap")}/${seg(id)}`, { signal });
    },

    /** POST /v1/ar/payments: recorded and posted at once. A retry with the same key returns the first result. */
    createAr(body: ArPaymentInput, idempotencyKey: string): Promise<ApiResult<ArPayment>> {
      return one<ArPayment>(paymentsPath("ar"), {
        method: "POST",
        headers: { ...JSON_HEADERS, "Idempotency-Key": idempotencyKey },
        body: JSON.stringify(body),
      });
    },

    /** POST /v1/ap/payments: a draft. */
    createAp(body: ApPaymentInput, idempotencyKey: string): Promise<ApiResult<ApPayment>> {
      return one<ApPayment>(paymentsPath("ap"), {
        method: "POST",
        headers: { ...JSON_HEADERS, "Idempotency-Key": idempotencyKey },
        body: JSON.stringify(body),
      });
    },

    /** PATCH /v1/ap/payments/{id}: drafts only. */
    updateAp(id: string, body: ApPaymentUpdate): Promise<ApiResult<ApPayment>> {
      return one<ApPayment>(`${paymentsPath("ap")}/${seg(id)}`, {
        method: "PATCH",
        headers: JSON_HEADERS,
        body: JSON.stringify(body),
      });
    },

    /** POST /v1/ap/payments/{id}/confirm, /cancel or /void. */
    stepAp(
      id: string,
      step: "confirm" | "cancel" | "void",
      idempotencyKey: string,
    ): Promise<ApiResult<ApPayment>> {
      return one<ApPayment>(`${paymentsPath("ap")}/${seg(id)}/${step}`, {
        method: "POST",
        headers: { "Idempotency-Key": idempotencyKey },
      });
    },

    /** POST /v1/ap/payments/{id}/allocations: applies the unallocated rest to posted bills. */
    allocateAp(
      id: string,
      allocations: AllocationInput[],
      idempotencyKey: string,
    ): Promise<ApiResult<ApPayment>> {
      return one<ApPayment>(`${paymentsPath("ap")}/${seg(id)}/allocations`, {
        method: "POST",
        headers: { ...JSON_HEADERS, "Idempotency-Key": idempotencyKey },
        body: JSON.stringify({ allocations }),
      });
    },

    /** DELETE /v1/ap/payments/{id}/allocations/{invoice_id} (204). */
    removeAllocation(id: string, invoiceId: string): Promise<ApiResult> {
      return send(apiFetch, `${paymentsPath("ap")}/${seg(id)}/allocations/${seg(invoiceId)}`, {
        method: "DELETE",
      });
    },

    /** GET /v1/partner/customers or /vendors (partner): active ones matching `q`, first page. */
    parties(ledger: Ledger, q: string, signal?: AbortSignal): Promise<ApiResult<Party[]>> {
      const query = new URLSearchParams({ status: "active", per_page: "20" });
      if (q) query.set("q", q);
      return one<Party[]>(`${partiesPath(ledger)}?${query}`, { signal });
    },

    /** GET /v1/partner/customers or /vendors (partner): every active one, for the large picker. */
    allParties(ledger: Ledger, signal?: AbortSignal): Promise<ApiResult<Party[]>> {
      return all<Party>(partiesPath(ledger), new URLSearchParams({ status: "active" }), signal, 3);
    },

    /** GET /v1/partner/customers/{id} or /vendors/{id} (partner). */
    party(ledger: Ledger, id: string, signal?: AbortSignal): Promise<ApiResult<Party>> {
      return one<Party>(`${partiesPath(ledger)}/${seg(id)}`, { signal });
    },

    /** GET /v1/ar/invoices or /v1/ap/invoices (invoicing) of one party, every page. */
    invoices(ledger: Ledger, partyId: string, signal?: AbortSignal): Promise<ApiResult<Invoice[]>> {
      const query = new URLSearchParams({ sort: "due_date" });
      query.set(ledger === "ar" ? "customer_id" : "vendor_id", partyId);
      return all<Invoice>(invoicesPath(ledger), query, signal);
    },

    /** GET /v1/ar/invoices/{id} or /v1/ap/invoices/{id} (invoicing). */
    invoice(ledger: Ledger, id: string, signal?: AbortSignal): Promise<ApiResult<Invoice>> {
      return one<Invoice>(`${invoicesPath(ledger)}/${seg(id)}`, { signal });
    },

    /** GET /v1/cash/accounts (accounting): every account, archived ones too (to name old payments). */
    cashAccounts(signal?: AbortSignal): Promise<ApiResult<CashAccount[]>> {
      return all<CashAccount>("/v1/cash/accounts", new URLSearchParams(), signal);
    },

    /** GET /v1/accounting/credit-cards (accounting). */
    creditCards(signal?: AbortSignal): Promise<ApiResult<CreditCard[]>> {
      return all<CreditCard>("/v1/accounting/credit-cards", new URLSearchParams(), signal);
    },

    /** GET /v1/purchasing/orders (order) of one vendor, for a down payment. */
    purchaseOrders(vendorId: string, signal?: AbortSignal): Promise<ApiResult<PurchaseOrder[]>> {
      return all<PurchaseOrder>(
        "/v1/purchasing/orders",
        new URLSearchParams({ vendor_id: vendorId }),
        signal,
      );
    },

    /** GET /v1/purchasing/orders/{id} (order). */
    purchaseOrder(id: string, signal?: AbortSignal): Promise<ApiResult<PurchaseOrder>> {
      return one<PurchaseOrder>(`/v1/purchasing/orders/${seg(id)}`, { signal });
    },

    /** GET /v1/purchasing/receipts/{id} (fulfillment). */
    receipt(id: string, signal?: AbortSignal): Promise<ApiResult<Receipt>> {
      return one<Receipt>(`/v1/purchasing/receipts/${seg(id)}`, { signal });
    },

    /** GET /v1/partner/vendors/{id}/bank-accounts (partner). */
    vendorBankAccounts(id: string, signal?: AbortSignal): Promise<ApiResult<VendorBankAccount[]>> {
      return one<VendorBankAccount[]>(`${partiesPath("ap")}/${seg(id)}/bank-accounts`, { signal });
    },

    /** GET /v1/sales/orders/{id} (order). */
    salesOrder(id: string, signal?: AbortSignal): Promise<ApiResult<SalesOrder>> {
      return one<SalesOrder>(`/v1/sales/orders/${seg(id)}`, { signal });
    },

    /** GET /v1/sales/deliveries?sales_order_id= (fulfillment), every page. */
    deliveries(salesOrderId: string, signal?: AbortSignal): Promise<ApiResult<Delivery[]>> {
      return all<Delivery>(
        "/v1/sales/deliveries",
        new URLSearchParams({ sales_order_id: salesOrderId }),
        signal,
      );
    },

    /** GET /v1/gl/journal-entries/{id} (accounting). */
    journalEntry(id: string, signal?: AbortSignal): Promise<ApiResult<JournalEntry>> {
      return one<JournalEntry>(`/v1/gl/journal-entries/${seg(id)}`, { signal });
    },

    /** GET /v1/ref/currencies (reference-data). */
    currencies(signal?: AbortSignal): Promise<ApiResult<Currency[]>> {
      return one<Currency[]>("/v1/ref/currencies", { signal });
    },
  };
}

export type Client = ReturnType<typeof createClient>;
