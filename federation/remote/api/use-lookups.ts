/**
 * Reads behind the payment screens: one payment, and the names and pickers that come from other
 * services (partner, invoicing, accounting, order, reference-data). Each is idle without its id.
 */
import { today } from "../lib/format";
import { sum, units } from "../lib/money";
import type { Invoice, Ledger } from "./types";
import { useClient } from "./use-client";
import { useRemote } from "./use-remote";

export function useArPayment(id: string | undefined) {
  const client = useClient();
  return useRemote((signal) => client.arPayment(id ?? "", signal), `ar/${id ?? ""}`, Boolean(id));
}

export function useApPayment(id: string | undefined) {
  const client = useClient();
  return useRemote((signal) => client.apPayment(id ?? "", signal), `ap/${id ?? ""}`, Boolean(id));
}

/** The customer (`ar`) or vendor (`ap`) of a payment. */
export function useParty(ledger: Ledger, id: string | undefined) {
  const client = useClient();
  return useRemote(
    (signal) => client.party(ledger, id ?? "", signal),
    `party/${ledger}/${id ?? ""}`,
    Boolean(id),
  );
}

/** Active customers or vendors matching `q`, for a picker. */
export function useParties(ledger: Ledger, q: string) {
  const client = useClient();
  return useRemote((signal) => client.parties(ledger, q, signal), `parties/${ledger}/${q}`);
}

/** Every active customer or vendor (first 300), for the large picker that filters on the device. */
export function useAllParties(ledger: Ledger) {
  const client = useClient();
  return useRemote((signal) => client.allParties(ledger, signal), `all-parties/${ledger}`);
}

export function useInvoice(ledger: Ledger, id: string | undefined) {
  const client = useClient();
  return useRemote(
    (signal) => client.invoice(ledger, id ?? "", signal),
    `invoice/${ledger}/${id ?? ""}`,
    Boolean(id),
  );
}

/**
 * The invoices of a party a payment in `currency` can settle: posted or partly paid, with an
 * amount still due, soonest due first.
 */
export function useOpenInvoices(ledger: Ledger, partyId: string | undefined, currency: string) {
  const client = useClient();
  const query = useRemote(
    (signal) => client.invoices(ledger, partyId ?? "", signal),
    `invoices/${ledger}/${partyId ?? ""}`,
    Boolean(partyId),
  );
  const open: Invoice[] = (query.data ?? [])
    .filter(
      (invoice) =>
        (invoice.status === "posted" || invoice.status === "partially_paid") &&
        invoice.currency === currency &&
        units(invoice.amount_due) > 0n,
    )
    .sort((a, b) => a.due_date.localeCompare(b.due_date));
  return { ...query, open };
}

export function useCashAccounts() {
  const client = useClient();
  return useRemote((signal) => client.cashAccounts(signal), "cash-accounts");
}

/** Only for vendor payments: a bill may be paid with a company credit card. */
export function useCreditCards(enabled: boolean) {
  const client = useClient();
  return useRemote((signal) => client.creditCards(signal), "credit-cards", enabled);
}

/** The purchase orders of a vendor, for a down payment. */
export function usePurchaseOrders(vendorId: string | undefined) {
  const client = useClient();
  return useRemote(
    (signal) => client.purchaseOrders(vendorId ?? "", signal),
    `orders/${vendorId ?? ""}`,
    Boolean(vendorId),
  );
}

export function useCurrencies() {
  const client = useClient();
  return useRemote((signal) => client.currencies(signal), "currencies");
}

/** The accounts a vendor is paid into. */
export function useVendorBankAccounts(vendorId: string | undefined) {
  const client = useClient();
  return useRemote(
    (signal) => client.vendorBankAccounts(vendorId ?? "", signal),
    `bank-accounts/${vendorId ?? ""}`,
    Boolean(vendorId),
  );
}

export function useJournalEntry(id: string | null | undefined) {
  const client = useClient();
  return useRemote(
    (signal) => client.journalEntry(id ?? "", signal),
    `journal/${id ?? ""}`,
    Boolean(id),
  );
}

/**
 * What a party owes (`ar`) or is owed (`ap`) in one currency, and how much of it is past due,
 * summed from its open invoices. `undefined` while it is read or when it cannot be.
 */
export function useBalance(ledger: Ledger, partyId: string, currency: string) {
  const { open, data } = useOpenInvoices(ledger, partyId || undefined, currency);
  if (!data || !currency) return undefined;
  const day = today();
  return {
    outstanding: sum(open.map((invoice) => invoice.amount_due)),
    overdue: sum(
      open.filter((invoice) => invoice.due_date < day).map((invoice) => invoice.amount_due),
    ),
  };
}
