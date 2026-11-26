import { PartyLine } from "@zerpto/ui";
import type { Ledger, PartyAddress } from "../api/types";
import { useBalance, useParty } from "../api/use-lookups";
import { useHost } from "../host";
import { useFormat } from "../lib/use-format";

/** The address on one line, leaving out the parts it does not have. */
function addressText(address: PartyAddress | null | undefined) {
  if (!address) return "";
  return [
    address.line1,
    address.line2,
    address.village,
    address.sub_district,
    address.district,
    address.province,
    address.postal_code,
    address.country,
  ]
    .map((part) => part?.trim())
    .filter(Boolean)
    .join(", ");
}

/**
 * The customer or vendor on one line: name (opens a card with tax id, payment terms, address and
 * what is open), code, primary contact, phone and email, plus a chip when something is overdue.
 * Read from the partner and invoicing services when the page opens. When the party cannot be
 * read, a quiet note says so and the page carries on.
 */
function PartySummary({ ledger, id, currency }: { ledger: Ledger; id: string; currency: string }) {
  const { t } = useHost();
  const td = t.doc;
  const format = useFormat();
  const { data: party, error } = useParty(ledger, id);
  const balance = useBalance(ledger, id, currency);

  if (!party) {
    return (
      <p className="text-sm text-zinc-500 dark:text-zinc-400">
        {t.ledgers[ledger].party}:{" "}
        {error ? (error.status === 403 ? td.partyNoAccess : td.partyUnavailable) : "…"}
      </p>
    );
  }

  const address = addressText(party.address);
  const days = party.payment_terms_days;
  const facts = [
    party.tax_id ? { label: td.taxId, value: party.tax_id, mono: true } : null,
    typeof days === "number" ? { label: td.paymentTerms, value: td.days(days) } : null,
    address ? { label: td.address, value: address } : null,
  ].filter((fact) => fact !== null);
  const stats = [
    balance ? { label: td.outstanding, value: format.money(balance.outstanding, currency) } : null,
    balance
      ? {
          label: t.common.overdue,
          value: format.money(balance.overdue, currency),
          tone: balance.overdue > 0n ? ("danger" as const) : undefined,
        }
      : null,
    // The limit is in the company's base currency, which this screen does not know: a plain
    // number, so it is never read as the payment's currency.
    ledger === "ar" && party.credit_limit
      ? { label: td.creditLimit, value: format.number(party.credit_limit) }
      : null,
  ].filter((stat) => stat !== null);

  return (
    <PartyLine
      name={party.name}
      code={party.code}
      subtitle={[party.code, party.category_name].filter(Boolean).join(" · ")}
      contact={party.contacts?.find((contact) => contact.primary)?.name}
      phone={party.phone ?? undefined}
      email={party.email ?? undefined}
      facts={facts}
      stats={stats}
      alert={
        balance && balance.overdue > 0n
          ? td.overdueChip(format.money(balance.overdue, currency))
          : undefined
      }
    />
  );
}

export function VendorLine({ id, currency }: { id: string; currency: string }) {
  return <PartySummary ledger="ap" id={id} currency={currency} />;
}

export function CustomerLine({ id, currency }: { id: string; currency: string }) {
  return <PartySummary ledger="ar" id={id} currency={currency} />;
}
