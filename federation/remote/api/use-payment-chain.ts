/**
 * What the vendor payment screens read of other services around the bills a payment is for: the
 * bills (invoicing), the goods receipts behind them (fulfillment) and the purchase orders (order).
 * The lookups are independent of the payment: one that fails or is forbidden only leaves its part
 * out. A part the user has no permission for is not asked for.
 */
import { useHost } from "../host";
import { chainAccess } from "../permissions";
import type { Invoice, PurchaseOrder, Receipt } from "./types";
import { useClient } from "./use-client";
import { useRemote } from "./use-remote";

export type PaymentChain = {
  /** The bills that could be read, by id. */
  bills: Map<string, Invoice>;
  /** Every bill asked for; `null` when they are not all known. */
  allBills: Invoice[] | null;
  /** The receipts behind the bills; `null` when they are not all known. */
  receipts: Receipt[] | null;
  /**
   * The orders of those receipts and of a down payment; `null` when one could not be read. While
   * `receipts` is `null` this may be only the down payment's order.
   */
  orders: PurchaseOrder[] | null;
};

/**
 * `purchaseOrderId` is a down payment's order. `known` are bills the page already holds: they are
 * not read again.
 */
export function usePaymentChain(
  billIds: string[],
  purchaseOrderId: string | null,
  known: Invoice[] = [],
) {
  const client = useClient();
  const access = chainAccess(useHost().permissions, "ap");
  const query = useRemote<PaymentChain>(
    async (signal) => {
      const results = await Promise.all(
        billIds.map(async (id) => {
          const held = known.find((bill) => bill.id === id);
          if (held) return held;
          if (!access.invoices) return null;
          const result = await client.invoice("ap", id, signal);
          return result.ok ? result.data : null;
        }),
      );
      const bills = results.flatMap((bill) => bill ?? []);
      const allBills = bills.length === billIds.length ? bills : null;

      let receipts: Receipt[] | null = null;
      if (allBills) {
        const ids = [...new Set(allBills.flatMap((bill) => bill.receipt_ids ?? []))];
        const read = access.goods
          ? (await Promise.all(ids.map((id) => client.receipt(id, signal)))).flatMap((result) =>
              result.ok ? [result.data] : [],
            )
          : [];
        if (read.length === ids.length) receipts = read;
      }

      const orderIds = [
        ...new Set([
          ...(purchaseOrderId ? [purchaseOrderId] : []),
          ...(receipts ?? []).flatMap((receipt) => receipt.purchase_order_ids),
        ]),
      ];
      const orders = access.orders
        ? (await Promise.all(orderIds.map((id) => client.purchaseOrder(id, signal)))).flatMap(
            (result) => (result.ok ? [result.data] : []),
          )
        : [];

      return {
        ok: true,
        data: {
          bills: new Map(bills.map((bill) => [bill.id, bill])),
          allBills,
          receipts,
          orders: orders.length === orderIds.length ? orders : null,
        },
      };
    },
    `chain/${billIds.join(",")}/${purchaseOrderId ?? ""}/${access.invoices}/${access.orders}/${access.goods}`,
  );
  return query.data;
}
