import { Initials, RichPicker, type RichOption } from "@zerpto/ui";
import { useMemo } from "react";
import type { Ledger } from "../api/types";
import { useAllParties } from "../api/use-lookups";
import { useHost } from "../host";

/**
 * The large first field of the new form: the customer or vendor, with what the partner service
 * knows (code, contact, place, payment terms). Balances and open orders are other services' and
 * are left out. The list is read once and searched on the device.
 */
export function RichPartyPicker({
  ledger,
  value,
  onChange,
  error,
  disabled,
  autoFocus,
}: {
  ledger: Ledger;
  value: string;
  onChange: (id: string) => void;
  error?: string;
  disabled?: boolean;
  autoFocus?: boolean;
}) {
  const { t } = useHost();
  const texts = t.ledgers[ledger];
  const parties = useAllParties(ledger);

  const options = useMemo<RichOption[]>(
    () =>
      (parties.data ?? []).map((party) => {
        const contact = party.contacts?.find((row) => row.primary) ?? party.contacts?.[0];
        const place = [party.address?.district, party.address?.province].filter(Boolean).join(", ");
        const days = party.payment_terms_days;
        return {
          value: party.id,
          title: party.name,
          code: party.code,
          media: <Initials name={party.name} />,
          details: [
            [contact?.name, place].filter(Boolean).join(" · "),
            typeof days === "number" ? t.payments.termsLine(t.doc.days(days)) : "",
          ].filter(Boolean),
        };
      }),
    [parties.data, t],
  );

  return (
    <RichPicker
      label={texts.party}
      value={value}
      onChange={onChange}
      options={options}
      placeholder={t.payments.pickPartyPlaceholder}
      emptyText={parties.error ? t.payments.cantLoadParties : texts.noParty}
      error={error}
      disabled={disabled}
      autoFocus={autoFocus}
    />
  );
}
