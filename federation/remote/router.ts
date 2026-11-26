import { BASE_ROUTE } from "./extension";
import type { Ledger } from "./api/types";

export type Route =
  | { page: "list"; ledger: Ledger }
  | { page: "form"; ledger: Ledger; id?: string }
  | { page: "detail"; ledger: Ledger; id: string }
  | { page: "not-found" };

const seg = encodeURIComponent;

/** App paths of the extension's pages. Build every link with these. */
export const paths = {
  overview: BASE_ROUTE,
  list: (ledger: Ledger) => `${BASE_ROUTE}/${ledger}`,
  create: (ledger: Ledger) => `${BASE_ROUTE}/${ledger}/new`,
  payment: (ledger: Ledger, id: string) => `${BASE_ROUTE}/${ledger}/${seg(id)}`,
  /** Only drafts of vendor payments can be changed; the customer page explains why it can't. */
  edit: (ledger: Ledger, id: string) => `${BASE_ROUTE}/${ledger}/${seg(id)}/edit`,
};

const page = (list: string) => (id: string) => `${list}/${seg(id)}`;

/**
 * Pages of other extensions that the flow bar links to (their `federation/remote/router.ts`), by
 * the ids their APIs give (`inv-`, `so-`, `dn-`, `bil-`, `po-`, `gr-`). Link them only for a user
 * who may read the document.
 */
export const chainPaths = {
  invoice: page("/invoicing/invoices"),
  salesOrder: page("/order/sales"),
  delivery: page("/fulfillment/deliveries"),
  bill: page("/invoicing/bills"),
  purchaseOrder: page("/order/purchasing"),
  receipt: page("/fulfillment/receipts"),
};

const LEDGERS: readonly string[] = ["ar", "ap"];

/**
 * Which page the host's current pathname asks for. `/payment` itself opens the customer payments,
 * the first menu entry.
 */
export function matchRoute(path: string): Route {
  const clean = path.replace(/\/+$/, "") || "/";
  if (clean === BASE_ROUTE) return { page: "list", ledger: "ar" };
  if (!clean.startsWith(`${BASE_ROUTE}/`)) return { page: "not-found" };
  const [first, id, action, ...rest] = clean.slice(BASE_ROUTE.length + 1).split("/");
  if (!LEDGERS.includes(first) || rest.length > 0) return { page: "not-found" };
  const ledger = first as Ledger;
  if (id === undefined) return { page: "list", ledger };
  if (id === "new") return action === undefined ? { page: "form", ledger } : { page: "not-found" };
  const paymentId = decodeURIComponent(id);
  if (action === undefined) return { page: "detail", ledger, id: paymentId };
  if (action === "edit") return { page: "form", ledger, id: paymentId };
  return { page: "not-found" };
}
