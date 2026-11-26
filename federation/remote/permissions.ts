import { EXTENSION_KEY } from "./extension";
import type { Ledger } from "./api/types";

/** The permissions `manifest.yaml` declares. */
export const permissionKeys = ["ar.read", "ar.manage", "ap.read", "ap.manage"].map(
  (permission) => `zerpto.${EXTENSION_KEY}.${permission}`,
);

/**
 * What the user may do with customer (`ar`) or vendor (`ap`) payments, from the `permissions` the
 * host passes. For showing and hiding controls only; the API enforces access. `.manage` also reads.
 */
export function paymentAccess(permissions: readonly string[], ledger: Ledger) {
  const manage = permissions.includes(`zerpto.${EXTENSION_KEY}.${ledger}.manage`);
  return {
    manage,
    read: manage || permissions.includes(`zerpto.${EXTENSION_KEY}.${ledger}.read`),
  };
}

/**
 * What of a payment's chain the user may read: the invoices or bills (invoicing), the sales or
 * purchase orders (order) and the deliveries or goods receipts (fulfillment). Their pages belong to
 * those extensions; a company without one has no such keys. The flow bar reads and links them only
 * with these.
 */
export function chainAccess(permissions: readonly string[], ledger: Ledger) {
  const reads = (extension: string, resource: string) =>
    permissions.includes(`zerpto.${extension}.${resource}.read`) ||
    permissions.includes(`zerpto.${extension}.${resource}.manage`);
  const side = ledger === "ar" ? "sales" : "purchasing";
  return {
    invoices: reads("invoicing", ledger),
    orders: reads("order", side),
    goods: reads("fulfillment", side),
  };
}
