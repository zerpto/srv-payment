/**
 * The wire shapes of `contract.openapi/specs/services/payment.yaml` (snake_case, as the API sends
 * them), and of the few reads of other services the screens need for pickers and names. Written
 * by hand because `@zerpto/sdk` is not regenerated for payment yet: replace this file and
 * `client.ts` with the SDK once it is.
 */

/** Which side of the ledger: money received from customers (`ar`) or paid to vendors (`ap`). */
export type Ledger = "ar" | "ap";

/** `PaymentAllocation`: how much of the payment went to one invoice (summed per invoice). */
export type Allocation = { invoice_id: string; amount: string };

/** `ArPaymentMethod`. */
export const AR_METHODS = ["bank_transfer", "cash", "card", "other"] as const;
/** `ApPaymentMethod` (a card payment has no method: it is `null`). */
export const AP_METHODS = ["bank_transfer", "cash", "other"] as const;
export type Method = (typeof AR_METHODS)[number];

/** `ArPayment` (`rcp-` id): posted when it is recorded, never changed afterwards. */
export type ArPayment = {
  id: string;
  customer_id: string;
  payment_date: string;
  currency: string;
  amount: string;
  method: Method;
  reference: string | null;
  cash_account_id: string;
  allocations: Allocation[];
  journal_entry_id: string;
  created_at: string;
};

export type ApPaymentStatus = "draft" | "posted" | "cancelled" | "void";

/** `PaymentSource`: exactly one is set. */
export type PaidVia = { cash_account_id: string | null; credit_card_id: string | null };

/** `ApPayment` (`apy-` id): a draft until confirmed. */
export type ApPayment = {
  id: string;
  vendor_id: string;
  payment_date: string;
  status: ApPaymentStatus;
  currency: string;
  amount: string;
  method: Exclude<Method, "card"> | null;
  reference: string | null;
  paid_via: PaidVia;
  allocations: Allocation[];
  purchase_order_id: string | null;
  unallocated_amount: string;
  journal_entry_id: string | null;
  created_at: string;
};

export type Payment = ArPayment | ApPayment;

export type AllocationInput = { invoice_id: string; amount: string };

/** `ArPaymentInput`. */
export type ArPaymentInput = {
  customer_id: string;
  payment_date: string;
  currency: string;
  amount: string;
  method?: Method;
  reference?: string | null;
  cash_account_id: string;
  allocations: AllocationInput[];
};

/** `ApPaymentInput`. */
export type ApPaymentInput = {
  vendor_id: string;
  payment_date: string;
  currency: string;
  amount: string;
  method?: Exclude<Method, "card"> | null;
  reference?: string | null;
  paid_via: { cash_account_id?: string; credit_card_id?: string };
  purchase_order_id?: string | null;
  allocations?: AllocationInput[];
};

/** `ApPaymentUpdate`: only what is sent changes; `null` clears method, reference, purchase order. */
export type ApPaymentUpdate = Partial<ApPaymentInput>;

/** The filters of `GET /v1/ar/payments` and `GET /v1/ap/payments`. */
export type PaymentFilters = {
  /** `customer_id` or `vendor_id`. */
  partyId?: string;
  /** AP only. */
  hasUnallocated?: boolean;
  /** AP only. */
  status?: ApPaymentStatus;
  /** `payment_date` or `-payment_date`; left out, the API's own order (newest first). */
  sort?: "payment_date" | "-payment_date";
};

/** `PageListMeta.pagination`. */
export type Pagination = {
  page: number;
  per_page: number;
  total_items: number;
  total_pages: number;
};

/** `Address` of a business partner. */
export type PartyAddress = {
  line1?: string | null;
  line2?: string | null;
  village?: string | null;
  sub_district?: string | null;
  district?: string | null;
  province?: string | null;
  postal_code?: string | null;
  country?: string | null;
};

/** A customer or vendor (`BusinessPartner` of partner.yaml): pickers, names and the vendor line. */
export type Party = {
  id: string;
  code: string;
  name: string;
  status: "active" | "archived";
  email?: string | null;
  phone?: string | null;
  tax_id?: string | null;
  address?: PartyAddress | null;
  payment_terms_days?: number | null;
  category_name?: string | null;
  /** In the base currency; `null` is no limit. */
  credit_limit?: string | null;
  contacts?: { name: string; primary: boolean }[];
};

/** `VendorBankAccount` of partner.yaml: an account the vendor is paid into. */
export type VendorBankAccount = {
  id: string;
  bank_name: string;
  account_number: string;
  account_holder: string;
  primary: boolean;
};

export type InvoiceStatus = "draft" | "posted" | "partially_paid" | "paid" | "void";

/** An `ArInvoice` or `ApInvoice` of invoicing.yaml, as far as the payment screens need it. */
export type Invoice = {
  id: string;
  /** Customer invoices carry `customer_id`, vendor bills `vendor_id`. */
  customer_id?: string;
  vendor_id?: string;
  number: string;
  status: InvoiceStatus;
  invoice_date: string;
  due_date: string;
  currency: string;
  total: string;
  amount_due: string;
  /** Vendor bills only: the number on the vendor's own invoice. */
  vendor_invoice_number?: string | null;
  /** Vendor bills only: the goods receipts the lines cover. */
  receipt_ids?: string[];
  /** Customer invoices only: the sales order and delivery each line bills. */
  lines?: { sales_order_id?: string | null; delivery_id?: string | null }[];
};

/** `SalesOrder` of order.yaml, as far as a customer payment's flow bar needs it. */
export type SalesOrder = {
  id: string;
  number: string;
  status: string;
  order_date: string;
  currency: string;
  total: string;
  quotation_id: string | null;
};

/** `Delivery` of fulfillment.yaml, as far as the flow bar needs it. */
export type Delivery = {
  id: string;
  number: string;
  status: string;
  delivery_date: string;
};

/** `JournalEntry` of accounting.yaml, to name the entry a payment booked. */
export type JournalEntry = { id: string; number: string };

/** `CashAccount` of accounting.yaml (`/v1/cash/accounts`). */
export type CashAccount = {
  id: string;
  kind: string;
  name: string;
  bank_name: string | null;
  account_number: string | null;
  currency: string;
  status: "active" | "archived";
};

/** `CreditCard` of accounting.yaml (`/v1/accounting/credit-cards`). */
export type CreditCard = {
  id: string;
  name: string;
  bank_name: string | null;
  card_number: string | null;
  currency: string;
  status: "active" | "archived";
};

/** `PurchaseOrder` of order.yaml: the down payment picker and the flow bar. */
export type PurchaseOrder = {
  id: string;
  number: string;
  status: string;
  currency: string;
  total: string;
  order_date?: string;
};

/** `GoodsReceipt` of fulfillment.yaml, as far as the flow bar needs it. */
export type Receipt = {
  id: string;
  number: string;
  status: "draft" | "posted" | "cancelled";
  received_date: string;
  purchase_order_ids: string[];
};

/** `Currency` of reference-data.yaml. */
export type Currency = { code: string; name: string; decimals: number };
