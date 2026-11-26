import type { Ledger } from "../api/types";
import { useParty } from "../api/use-lookups";
import { useHost } from "../host";

/** The name of a customer (`ar`) or vendor (`ap`), read from the partner service. */
export function PartyName({ ledger, id }: { ledger: Ledger; id: string }) {
  const { t } = useHost();
  const party = useParty(ledger, id);
  if (party.data) return <>{party.data.name}</>;
  if (party.isError) return <span className="text-zinc-400">{t.common.unknown}</span>;
  return (
    <span className="inline-block h-3.5 w-24 animate-pulse rounded bg-zinc-200 align-middle dark:bg-white/10" />
  );
}
