import { ComboboxField } from "@zerpto/ui";
import { useMemo, useState } from "react";
import type { Ledger } from "../api/types";
import { useParties, useParty } from "../api/use-lookups";
import { useHost } from "../host";
import { useDebouncedValue } from "../lib/use-debounced-value";

/** Customer or vendor picker with search on the partner service. `value` "" means none / any. */
export function PartyField({
  ledger,
  value,
  onChange,
  label,
  error,
  disabled,
  anyLabel,
  compact,
}: {
  ledger: Ledger;
  value: string;
  onChange: (id: string) => void;
  label: string;
  error?: string;
  disabled?: boolean;
  /** Adds a leading "all" option that selects "". */
  anyLabel?: string;
  compact?: boolean;
}) {
  const { t } = useHost();
  const texts = t.ledgers[ledger];
  const [query, setQuery] = useState("");
  const q = useDebouncedValue(query.trim(), 250);
  const list = useParties(ledger, q);
  const selected = useParty(ledger, value || undefined);

  const options = useMemo(
    () => [
      ...(anyLabel ? [{ value: "", label: anyLabel }] : []),
      ...(list.data ?? []).map((party) => ({
        value: party.id,
        label: party.name,
        description: party.code,
      })),
    ],
    [list.data, anyLabel],
  );
  const selectedOption = value
    ? selected.data
      ? { value, label: selected.data.name, description: selected.data.code }
      : { value, label: "…" }
    : anyLabel
      ? { value: "", label: anyLabel }
      : null;

  return (
    <ComboboxField
      label={label}
      value={value}
      onChange={onChange}
      options={options}
      selected={selectedOption}
      onSearch={setQuery}
      loading={list.isPending}
      placeholder={texts.searchParty}
      emptyText={texts.noParty}
      error={error}
      disabled={disabled}
      compact={compact}
    />
  );
}
