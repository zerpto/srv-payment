/**
 * What the customer payment screens read of other services around the invoices a payment is for:
 * the invoices (invoicing), the sales orders they bill (order) and the deliveries (fulfillment).
 * The lookups are independent of the payment: one that fails or is forbidden only leaves its part
 * out. A part the user has no permission for is not asked for.
 */
import { useHost } from "../host";
import { chainAccess } from "../permissions";
import type { Delivery, Invoice, SalesOrder } from "./types";
import { useClient } from "./use-client";
import { useRemote } from "./use-remote";

export type ArChain = {
  /** The invoices that could be read, by id. */
  invoices: Map<string, Invoice>;
  /** Every invoice asked for; `null` when they are not all known. */
  allInvoices: Invoice[] | null;
  /** The sales orders those invoices bill; `null` when they are not all known. */
  orders: SalesOrder[] | null;
  /** The deliveries those invoices bill; `null` when they are not all known. */
  deliveries: Delivery[] | null;
};

const unique = (values: (string | null | undefined)[]) => [
  ...new Set(values.filter((value): value is string => Boolean(value))),
];

/** `known` are invoices the page already holds: they are not read again. */
export function useArChain(invoiceIds: string[], known: Invoice[] = []) {
  const client = useClient();
  const access = chainAccess(useHost().permissions, "ar");
  const query = useRemote<ArChain>(
    async (signal) => {
      const results = await Promise.all(
        invoiceIds.map(async (id) => {
          const held = known.find((invoice) => invoice.id === id);
          if (held) return held;
          if (!access.invoices) return null;
          const result = await client.invoice("ar", id, signal);
          return result.ok ? result.data : null;
        }),
      );
      const invoices = results.flatMap((invoice) => invoice ?? []);
      const allInvoices = invoices.length === invoiceIds.length ? invoices : null;

      let orders: SalesOrder[] | null = null;
      let deliveries: Delivery[] | null = null;
      if (allInvoices) {
        const lines = allInvoices.flatMap((invoice) => invoice.lines ?? []);
        const orderIds = unique(lines.map((line) => line.sales_order_id));
        const deliveryIds = unique(lines.map((line) => line.delivery_id));

        const read = access.orders
          ? (await Promise.all(orderIds.map((id) => client.salesOrder(id, signal)))).flatMap(
              (result) => (result.ok ? [result.data] : []),
            )
          : [];
        if (read.length === orderIds.length) orders = read;

        // Deliveries are listed per order: one billed without an order cannot be found.
        const lists =
          access.goods && deliveryIds.length
            ? await Promise.all(orderIds.map((id) => client.deliveries(id, signal)))
            : [];
        const found = lists
          .flatMap((result) => (result.ok ? result.data : []))
          .filter((delivery) => deliveryIds.includes(delivery.id));
        if (found.length === deliveryIds.length) deliveries = found;
      }

      return {
        ok: true,
        data: {
          invoices: new Map(invoices.map((invoice) => [invoice.id, invoice])),
          allInvoices,
          orders,
          deliveries,
        },
      };
    },
    `ar-chain/${invoiceIds.join(",")}/${access.invoices}/${access.orders}/${access.goods}`,
  );
  return query.data;
}
