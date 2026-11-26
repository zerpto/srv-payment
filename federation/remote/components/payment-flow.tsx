import {
  BanknotesIcon,
  DocumentTextIcon,
  ReceiptPercentIcon,
  ShoppingCartIcon,
  TruckIcon,
} from "@heroicons/react/24/outline";
import { FlowBar, type FlowDocument, type FlowStage } from "@zerpto/ui";
import type { Invoice } from "../api/types";
import { type ArChain, useArChain } from "../api/use-ar-chain";
import { type PaymentChain, usePaymentChain } from "../api/use-payment-chain";
import { useHost } from "../host";
import { useFormat } from "../lib/use-format";
import { chainAccess } from "../permissions";
import { chainPaths } from "../router";
import { soonStage } from "./soon";

/**
 * The saved payment of a detail or edit page; left out on the new form, where the payment is the
 * current step and does not exist yet.
 */
type Saved = { id: string; label: string; posted: boolean };

/**
 * A step of another service's documents, the ones this payment comes from. None: an empty step.
 * `null` (not all of them are known: no permission, still loading, or a read failed): an
 * unavailable step, which claims nothing and links nowhere.
 */
function sourceStage(
  step: Pick<FlowStage, "key" | "label" | "icon">,
  documents: FlowDocument[] | null,
): FlowStage {
  if (!documents) return { ...step, state: "none", unavailable: true, documents: [] };
  return {
    ...step,
    state: documents.length > 0 ? "done" : "none",
    documents,
    // Several documents open a menu instead.
    href: documents.length === 1 ? documents[0].href : undefined,
  };
}

/** The first step of both chains: nothing serves quotations yet. */
function useQuotationStage(kind: "quotation" | "rfq"): FlowStage {
  const { t } = useHost();
  return soonStage(
    {
      key: "quotation",
      label: t.doc.stages[kind],
      icon: DocumentTextIcon,
      hint: t.soon.flowHint,
    },
    t.soon.badge,
  );
}

/** The chain of a payment on the shared flow bar: the steps before it and this payment. */
function Bar({ before, payment }: { before: FlowStage[]; payment?: Saved }) {
  const { t } = useHost();
  const stages: FlowStage[] = [
    ...before,
    {
      key: "payment",
      label: t.doc.stages.payment,
      icon: BanknotesIcon,
      state: payment?.posted ? "done" : "open",
      documents: payment ? [{ id: payment.id, number: payment.label }] : [],
    },
  ];
  return (
    <FlowBar
      stages={stages}
      current="payment"
      anchor={payment ? "payment" : undefined}
      pending={payment ? undefined : "payment"}
      compact
    />
  );
}

/** An invoice or bill as a step's document. */
function useInvoiceDocument(href: (id: string) => string) {
  const format = useFormat();
  return (invoice: Invoice): FlowDocument => ({
    id: invoice.id,
    number: invoice.number,
    date: format.day(invoice.invoice_date),
    amount: format.money(invoice.total, invoice.currency),
    href: href(invoice.id),
  });
}

/**
 * Quotation, sales order, delivery, invoice, this payment. The order, delivery and invoice steps
 * link to their pages in the order, fulfillment and invoicing extensions, each only with that
 * extension's read permission. Quotation shows disabled with "Soon". `chain` is `undefined` while
 * it is read.
 */
export function ArPaymentFlow({ chain, payment }: { chain: ArChain | undefined; payment?: Saved }) {
  const { t, permissions } = useHost();
  const labels = t.doc.stages;
  const access = chainAccess(permissions, "ar");
  const format = useFormat();
  const invoiceDocument = useInvoiceDocument(chainPaths.invoice);
  const quotation = useQuotationStage("quotation");

  return (
    <Bar
      payment={payment}
      before={[
        quotation,
        sourceStage(
          { key: "order", label: labels.salesOrder, icon: ShoppingCartIcon },
          chain?.orders?.map((order) => ({
            id: order.id,
            number: order.number,
            date: format.day(order.order_date),
            amount: format.money(order.total, order.currency),
            href: chainPaths.salesOrder(order.id),
          })) ?? null,
        ),
        sourceStage(
          { key: "delivery", label: labels.delivery, icon: TruckIcon },
          chain?.deliveries?.map((delivery) => ({
            id: delivery.id,
            number: delivery.number,
            date: format.day(delivery.delivery_date),
            href: chainPaths.delivery(delivery.id),
          })) ?? null,
        ),
        sourceStage(
          { key: "invoice", label: labels.invoice, icon: ReceiptPercentIcon },
          // The page may hold an invoice this user may not read the page of.
          (access.invoices && chain?.allInvoices?.map(invoiceDocument)) || null,
        ),
      ]}
    />
  );
}

/**
 * Quotation, purchase order, goods receipt, bill, this payment, linked the same way. A down payment
 * has only its purchase order.
 */
export function ApPaymentFlow({
  chain,
  payment,
}: {
  chain: PaymentChain | undefined;
  payment?: Saved;
}) {
  const { t, permissions } = useHost();
  const labels = t.doc.stages;
  const access = chainAccess(permissions, "ap");
  const format = useFormat();
  const billDocument = useInvoiceDocument(chainPaths.bill);
  const quotation = useQuotationStage("rfq");
  // Without every receipt, which orders there are is not known.
  const orders = chain?.receipts ? chain.orders : null;

  return (
    <Bar
      payment={payment}
      before={[
        quotation,
        sourceStage(
          { key: "order", label: labels.order, icon: ShoppingCartIcon },
          orders?.map((order) => ({
            id: order.id,
            number: order.number,
            date: order.order_date ? format.day(order.order_date) : undefined,
            amount: format.money(order.total, order.currency),
            href: chainPaths.purchaseOrder(order.id),
          })) ?? null,
        ),
        sourceStage(
          { key: "receipt", label: labels.receipt, icon: TruckIcon },
          chain?.receipts?.map((receipt) => ({
            id: receipt.id,
            number: receipt.number,
            date: format.day(receipt.received_date),
            href: chainPaths.receipt(receipt.id),
          })) ?? null,
        ),
        sourceStage(
          { key: "bill", label: labels.bill, icon: ReceiptPercentIcon },
          (access.invoices && chain?.allBills?.map(billDocument)) || null,
        ),
      ]}
    />
  );
}

/** The bar of a new customer payment started from `invoice`. */
export function FromInvoiceFlow({ invoice }: { invoice: Invoice }) {
  return <ArPaymentFlow chain={useArChain([invoice.id], [invoice])} />;
}

/** The bar of a new vendor payment started from `bill`. */
export function FromBillFlow({ bill }: { bill: Invoice }) {
  return <ApPaymentFlow chain={usePaymentChain([bill.id], null, [bill])} />;
}
