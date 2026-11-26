import type { ExtensionApiFetch } from "@zerpto/ui/extension";
import type {
  ApPayment,
  ArPayment,
  CashAccount,
  CreditCard,
  Delivery,
  Invoice,
  Party,
  PurchaseOrder,
  Receipt,
  SalesOrder,
  VendorBankAccount,
} from "../api/types";
import { toDecimal, units } from "../lib/money";

/**
 * Stands in for the platform API in the standalone preview: the payment endpoints over an
 * in-memory store, and canned answers for the lookups of other services. Nothing is posted to a
 * ledger; confirm and void only change the status.
 */

const customers: Party[] = [
  {
    id: "cus-0b9f6c4e-1d1a-4d39-9c5e-2f6c1a9b7e01",
    code: "C-001",
    name: "PT Maju Jaya",
    status: "active",
  },
  {
    id: "cus-0b9f6c4e-1d1a-4d39-9c5e-2f6c1a9b7e02",
    code: "C-002",
    name: "CV Sinar Abadi",
    status: "active",
    category_name: "Retail",
    phone: "+62 22 555 0188",
    email: "ap@sinar-abadi.example",
    tax_id: "02.345.678.9-012.000",
    payment_terms_days: 14,
    credit_limit: "25000000.00",
    contacts: [{ name: "Rina Wijaya", primary: true }],
  },
];
const vendors: Party[] = [
  {
    id: "vnd-5a1e7c22-8f43-4b6e-a0d1-6b2c9e4f3a01",
    code: "V-001",
    name: "PT Sumber Makmur",
    status: "active",
    phone: "+62 21 555 0142",
    email: "finance@sumber-makmur.example",
    tax_id: "01.234.567.8-012.000",
    payment_terms_days: 30,
    address: { line1: "Jl. Industri 12", district: "Cikarang", province: "Jawa Barat" },
  },
];

const vendorBankAccounts: VendorBankAccount[] = [
  {
    id: "vba-2a4c6e58-7d9f-4f69-b1a3-0192f3c64c5e",
    bank_name: "BCA",
    account_number: "555-0123-456",
    account_holder: "PT Sumber Makmur",
    primary: true,
  },
];

const salesOrders: SalesOrder[] = [
  {
    id: "so-6a7b8c9d-0e1f-4a2b-9c3d-4e5f6a7b8c01",
    number: "SO-2026-0019",
    status: "delivered",
    order_date: "2026-11-15",
    currency: "IDR",
    total: "2200000.00",
    quotation_id: null,
  },
];
const deliveries: Delivery[] = [
  {
    id: "dn-7b8c9d0e-1f2a-4b3c-8d4e-5f6a7b8c9d01",
    number: "DN-2026-0014",
    status: "posted",
    delivery_date: "2026-11-18",
  },
];

const arInvoices: Invoice[] = [
  {
    id: "inv-7d2c1b0a-0e9f-4a8b-9c7d-6e5f4a3b2c01",
    number: "INV-2026-0012",
    status: "posted",
    invoice_date: "2026-11-02",
    due_date: "2026-12-02",
    currency: "IDR",
    total: "5500000.00",
    amount_due: "5500000.00",
  },
  {
    id: "inv-7d2c1b0a-0e9f-4a8b-9c7d-6e5f4a3b2c02",
    number: "INV-2026-0015",
    status: "partially_paid",
    invoice_date: "2026-11-20",
    due_date: "2026-12-20",
    currency: "IDR",
    total: "2200000.00",
    amount_due: "1200000.00",
    lines: [{ sales_order_id: salesOrders[0].id, delivery_id: deliveries[0].id }],
  },
];
const apInvoices: Invoice[] = [
  {
    id: "bil-3e4f5a6b-7c8d-4e9f-a0b1-c2d3e4f5a601",
    number: "BILL-2026-0031",
    status: "posted",
    invoice_date: "2026-11-10",
    due_date: "2026-12-10",
    currency: "IDR",
    total: "8000000.00",
    amount_due: "8000000.00",
    vendor_invoice_number: "SM/INV/1182",
    receipt_ids: ["gr-4d5e6f7a-8b9c-4d0e-9f1a-2b3c4d5e6f01"],
  },
];

const cashAccounts: CashAccount[] = [
  {
    id: "cash-1f2e3d4c-5b6a-4798-8a7b-6c5d4e3f2a01",
    kind: "bank",
    name: "BCA Operasional",
    bank_name: "BCA",
    account_number: "123-456-7890",
    currency: "IDR",
    status: "active",
  },
  {
    id: "cash-1f2e3d4c-5b6a-4798-8a7b-6c5d4e3f2a02",
    kind: "cash",
    name: "Kas Kecil",
    bank_name: null,
    account_number: null,
    currency: "IDR",
    status: "active",
  },
];
const creditCards: CreditCard[] = [
  {
    id: "cc-9a8b7c6d-5e4f-4a3b-8c2d-1e0f9a8b7c01",
    name: "Corporate Visa",
    bank_name: "Mandiri",
    card_number: "•••• 4242",
    currency: "IDR",
    status: "active",
  },
];

const purchaseOrders: PurchaseOrder[] = [
  {
    id: "po-8b9c0d1e-2f3a-4b4c-8d5e-6f7a8b9c0d01",
    number: "PO-2026-0042",
    status: "received",
    currency: "IDR",
    total: "12000000.00",
    order_date: "2026-11-01",
  },
];
const receipts: Receipt[] = [
  {
    id: "gr-4d5e6f7a-8b9c-4d0e-9f1a-2b3c4d5e6f01",
    number: "GR-2026-0027",
    status: "posted",
    received_date: "2026-11-08",
    purchase_order_ids: [purchaseOrders[0].id],
  },
];

const arPayments: ArPayment[] = [
  {
    id: "rcp-2b3c4d5e-6f7a-4b8c-9d0e-1f2a3b4c5d01",
    customer_id: customers[1].id,
    payment_date: "2026-11-25",
    currency: "IDR",
    amount: "1000000.00",
    method: "bank_transfer",
    reference: "TRF 88123",
    cash_account_id: cashAccounts[0].id,
    allocations: [{ invoice_id: arInvoices[1].id, amount: "1000000.00" }],
    journal_entry_id: "jen-4c5d6e7f-8a9b-4c0d-9e1f-2a3b4c5d6e01",
    created_at: "2026-11-25T03:00:00Z",
  },
];
const apPayments: ApPayment[] = [
  {
    id: "apy-6e7f8a9b-0c1d-4e2f-8a3b-4c5d6e7f8a01",
    vendor_id: vendors[0].id,
    payment_date: "2026-11-28",
    status: "posted",
    currency: "IDR",
    amount: "3000000.00",
    method: "bank_transfer",
    reference: "DP PO-0042",
    paid_via: { cash_account_id: cashAccounts[0].id, credit_card_id: null },
    allocations: [],
    purchase_order_id: null,
    unallocated_amount: "3000000.00",
    journal_entry_id: "jen-4c5d6e7f-8a9b-4c0d-9e1f-2a3b4c5d6e02",
    created_at: "2026-11-28T03:00:00Z",
  },
  {
    id: "apy-6e7f8a9b-0c1d-4e2f-8a3b-4c5d6e7f8a02",
    vendor_id: vendors[0].id,
    payment_date: "2026-12-05",
    status: "posted",
    currency: "IDR",
    amount: "6000000.00",
    method: "bank_transfer",
    reference: "TRF 99120",
    paid_via: { cash_account_id: cashAccounts[0].id, credit_card_id: null },
    allocations: [{ invoice_id: apInvoices[0].id, amount: "5000000.00" }],
    purchase_order_id: null,
    unallocated_amount: "1000000.00",
    journal_entry_id: "jen-4c5d6e7f-8a9b-4c0d-9e1f-2a3b4c5d6e03",
    created_at: "2026-12-05T03:00:00Z",
  },
  {
    id: "apy-6e7f8a9b-0c1d-4e2f-8a3b-4c5d6e7f8a03",
    vendor_id: vendors[0].id,
    payment_date: "2026-12-09",
    status: "draft",
    currency: "IDR",
    amount: "2000000.00",
    method: null,
    reference: null,
    paid_via: { cash_account_id: null, credit_card_id: creditCards[0].id },
    allocations: [],
    purchase_order_id: purchaseOrders[0].id,
    unallocated_amount: "2000000.00",
    journal_entry_id: null,
    created_at: "2026-12-09T03:00:00Z",
  },
];

function json(status: number, body?: unknown) {
  if (body === undefined) return new Response(null, { status });
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json" },
  });
}

function page<T>(rows: T[]) {
  return json(200, {
    data: rows,
    meta: { pagination: { page: 1, per_page: 100, total_items: rows.length, total_pages: 1 } },
  });
}

/** `?sort=payment_date` or `-payment_date`; otherwise as stored. */
function sorted<T extends { payment_date: string }>(rows: T[], sort: string | null) {
  if (!sort) return rows;
  const direction = sort.startsWith("-") ? -1 : 1;
  return [...rows].sort((a, b) => direction * a.payment_date.localeCompare(b.payment_date));
}

const notFound = () => json(404, { error: { message: "Not found" } });

function unallocated(payment: ApPayment) {
  const applied = payment.allocations.reduce((total, row) => total + units(row.amount), 0n);
  return toDecimal(units(payment.amount) - applied);
}

/** Folds allocations into one row per bill, as the API answers. */
function merged(rows: { invoice_id: string; amount: string }[]) {
  const byBill = new Map<string, bigint>();
  for (const row of rows)
    byBill.set(row.invoice_id, (byBill.get(row.invoice_id) ?? 0n) + units(row.amount));
  return [...byBill].map(([invoice_id, amount]) => ({ invoice_id, amount: toDecimal(amount) }));
}

function newId(prefix: string) {
  return `${prefix}-${crypto.randomUUID()}`;
}

async function body(init?: RequestInit) {
  return typeof init?.body === "string" ? JSON.parse(init.body) : {};
}

export const mockApiFetch: ExtensionApiFetch = async (path, init) => {
  const url = new URL(path, "http://mock");
  const method = init?.method ?? "GET";
  const parts = url.pathname.split("/").filter(Boolean).map(decodeURIComponent);
  const query = url.searchParams;
  await new Promise((resolve) => setTimeout(resolve, 150));

  // Lookups of other services.
  if (parts[1] === "partner" && parts[4] === "bank-accounts") {
    return json(200, { data: parts[3] === vendors[0].id ? vendorBankAccounts : [], meta: {} });
  }
  if (parts[1] === "sales" && parts[2] === "orders") {
    const order = salesOrders.find((row) => row.id === parts[3]);
    return order ? json(200, { data: order, meta: {} }) : notFound();
  }
  if (url.pathname === "/v1/sales/deliveries") {
    return page(query.get("sales_order_id") === salesOrders[0].id ? deliveries : []);
  }
  if (parts[1] === "gl") {
    return json(200, { data: { id: parts[3], number: "JV-2026-0102" }, meta: {} });
  }
  if (url.pathname === "/v1/partner/customers") return page(customers);
  if (url.pathname === "/v1/partner/vendors") return page(vendors);
  if (parts[1] === "partner" && parts.length === 4) {
    const party = [...customers, ...vendors].find((row) => row.id === parts[3]);
    return party ? json(200, { data: party, meta: {} }) : notFound();
  }
  if (parts[2] === "invoices") {
    const rows = parts[1] === "ar" ? arInvoices : apInvoices;
    if (parts.length === 4) {
      const invoice = rows.find((row) => row.id === parts[3]);
      return invoice ? json(200, { data: invoice, meta: {} }) : notFound();
    }
    return page(rows);
  }
  if (url.pathname === "/v1/cash/accounts") return page(cashAccounts);
  if (url.pathname === "/v1/accounting/credit-cards") return page(creditCards);
  if (url.pathname === "/v1/purchasing/orders") return page(purchaseOrders);
  if (parts[1] === "purchasing" && parts.length === 4) {
    const rows: { id: string }[] = parts[2] === "orders" ? purchaseOrders : receipts;
    const row = rows.find((item) => item.id === parts[3]);
    return row ? json(200, { data: row, meta: {} }) : notFound();
  }
  if (url.pathname === "/v1/ref/currencies") {
    return json(200, {
      data: [
        { code: "IDR", name: "Rupiah", decimals: 2 },
        { code: "USD", name: "US Dollar", decimals: 2 },
      ],
      meta: {},
    });
  }

  // Customer payments.
  if (url.pathname === "/v1/ar/payments") {
    if (method === "POST") {
      const input = await body(init);
      const payment: ArPayment = {
        ...input,
        id: newId("rcp"),
        method: input.method ?? "bank_transfer",
        reference: input.reference ?? null,
        allocations: merged(input.allocations ?? []),
        journal_entry_id: newId("jen"),
        created_at: new Date().toISOString(),
      };
      arPayments.unshift(payment);
      return json(201, { data: payment, meta: {} });
    }
    const customer = query.get("customer_id");
    return page(
      sorted(
        arPayments.filter((row) => !customer || row.customer_id === customer),
        query.get("sort"),
      ),
    );
  }
  if (parts[1] === "ar" && parts[2] === "payments" && parts.length === 4) {
    const payment = arPayments.find((row) => row.id === parts[3]);
    return payment ? json(200, { data: payment, meta: {} }) : notFound();
  }

  // Vendor payments.
  if (url.pathname === "/v1/ap/payments") {
    if (method === "POST") {
      const input = await body(init);
      const payment: ApPayment = {
        id: newId("apy"),
        vendor_id: input.vendor_id,
        payment_date: input.payment_date,
        status: "draft",
        currency: input.currency,
        amount: input.amount,
        method: input.method ?? null,
        reference: input.reference ?? null,
        paid_via: {
          cash_account_id: input.paid_via?.cash_account_id ?? null,
          credit_card_id: input.paid_via?.credit_card_id ?? null,
        },
        allocations: merged(input.allocations ?? []),
        purchase_order_id: input.purchase_order_id ?? null,
        unallocated_amount: "0",
        journal_entry_id: null,
        created_at: new Date().toISOString(),
      };
      payment.unallocated_amount = unallocated(payment);
      apPayments.unshift(payment);
      return json(201, { data: payment, meta: {} });
    }
    const vendor = query.get("vendor_id");
    const open = query.get("has_unallocated") === "true";
    const status = query.get("status");
    return page(
      sorted(
        apPayments.filter(
          (row) =>
            (!vendor || row.vendor_id === vendor) &&
            (!status || row.status === status) &&
            (!open || units(row.unallocated_amount) > 0n),
        ),
        query.get("sort"),
      ),
    );
  }
  if (parts[1] === "ap" && parts[2] === "payments" && parts.length >= 4) {
    const payment = apPayments.find((row) => row.id === parts[3]);
    if (!payment) return notFound();
    const action = parts[4];
    if (!action && method === "GET") return json(200, { data: payment, meta: {} });
    if (!action && method === "PATCH") {
      const input = await body(init);
      Object.assign(payment, {
        ...input,
        paid_via: {
          cash_account_id: input.paid_via?.cash_account_id ?? null,
          credit_card_id: input.paid_via?.credit_card_id ?? null,
        },
        allocations: merged(input.allocations ?? payment.allocations),
      });
      payment.unallocated_amount = unallocated(payment);
      return json(200, { data: payment, meta: {} });
    }
    if (action === "confirm" || action === "cancel" || action === "void") {
      payment.status = { confirm: "posted", cancel: "cancelled", void: "void" }[
        action
      ] as ApPayment["status"];
      if (action === "confirm") payment.journal_entry_id = newId("jen");
      return json(200, { data: payment, meta: {} });
    }
    if (action === "allocations" && method === "POST") {
      const input = await body(init);
      payment.allocations = merged([...payment.allocations, ...input.allocations]);
      payment.unallocated_amount = unallocated(payment);
      return json(200, { data: payment, meta: {} });
    }
    if (action === "allocations" && method === "DELETE" && parts[5]) {
      payment.allocations = payment.allocations.filter((row) => row.invoice_id !== parts[5]);
      payment.unallocated_amount = unallocated(payment);
      return json(204);
    }
  }

  return json(404, { error: { message: "Not mocked" } });
};
