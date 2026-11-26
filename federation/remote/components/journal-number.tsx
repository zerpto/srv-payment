import { useJournalEntry } from "../api/use-lookups";

/** The number of the journal entry a payment booked; its id while unread or without access. */
export function JournalNumber({ id }: { id: string }) {
  const entry = useJournalEntry(id);
  return (
    <p className="font-mono text-xs break-all text-zinc-900 dark:text-white">
      {entry.data?.number ?? id}
    </p>
  );
}
