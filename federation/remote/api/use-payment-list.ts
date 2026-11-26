import { useCallback, useEffect, useRef, useState } from "react";
import type { ApiError } from "./result";
import type { Ledger, Payment, PaymentFilters } from "./types";
import { useClient } from "./use-client";
import { useRemote } from "./use-remote";

const PER_PAGE = 25;

type Loaded = {
  /** What was asked, so an answer to an older question is never shown. */
  id: string;
  rows: Payment[];
  page: number;
  totalPages: number;
  error: ApiError | null;
};

/**
 * The payments of `ledger` with `filters`, one page at a time ("load more"): `rows` is every
 * loaded page. Shaped as `TableList` for `DataTable`. Reloads from page 1 when the filter changes
 * or after `refetch`.
 */
export function usePaymentList(ledger: Ledger, filters: PaymentFilters) {
  const client = useClient();
  const [attempt, setAttempt] = useState(0);
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const [loadingMore, setLoadingMore] = useState(false);
  const { partyId, hasUnallocated, status, sort } = filters;
  const id = `${ledger}|${partyId ?? ""}|${hasUnallocated ? 1 : 0}|${status ?? ""}|${sort ?? ""}|${attempt}`;
  const currentId = useRef(id);
  currentId.current = id;

  useEffect(() => {
    const controller = new AbortController();
    client
      .list(ledger, { partyId, hasUnallocated, status, sort }, 1, PER_PAGE, controller.signal)
      .then((result) => {
        if (controller.signal.aborted) return;
        setLoadingMore(false);
        setLoaded(
          result.ok
            ? {
                id,
                rows: result.data.data,
                page: 1,
                totalPages: result.data.meta.pagination.total_pages,
                error: null,
              }
            : { id, rows: [], page: 1, totalPages: 1, error: result },
        );
      });
    return () => controller.abort();
  }, [client, ledger, partyId, hasUnallocated, status, sort, id]);

  const current = loaded?.id === id ? loaded : null;
  const hasNextPage =
    current !== null && current.error === null && current.page < current.totalPages;

  const fetchNextPage = useCallback(async () => {
    if (!current || loadingMore) return;
    setLoadingMore(true);
    const result = await client.list(
      ledger,
      { partyId, hasUnallocated, status, sort },
      current.page + 1,
      PER_PAGE,
    );
    // The filter changed meanwhile: this page belongs to another list.
    if (currentId.current !== id) return;
    setLoadingMore(false);
    if (!result.ok) return;
    const known = new Set(current.rows.map((row) => row.id));
    setLoaded({
      ...current,
      rows: [...current.rows, ...result.data.data.filter((row) => !known.has(row.id))],
      page: current.page + 1,
      totalPages: result.data.meta.pagination.total_pages,
    });
  }, [client, current, id, ledger, loadingMore, partyId, hasUnallocated, status, sort]);

  return {
    rows: current?.rows ?? [],
    isPending: current === null,
    isError: current?.error != null,
    error: current?.error ?? null,
    refetch: () => setAttempt((count) => count + 1),
    hasNextPage,
    isFetchingNextPage: loadingMore,
    fetchNextPage,
  };
}

/** The statuses a vendor payment list can be narrowed to; `all` is no filter. */
export const STATUS_FILTERS = ["all", "draft", "posted", "cancelled", "void"] as const;
export type StatusFilter = (typeof STATUS_FILTERS)[number];

/**
 * How many vendor payments each status has under the other filters, from the `total_items` of one
 * row asked per status. A status whose count could not be read is left out.
 */
export function useStatusCounts(filters: Pick<PaymentFilters, "partyId" | "hasUnallocated">) {
  const client = useClient();
  const { partyId, hasUnallocated } = filters;
  const query = useRemote<Partial<Record<StatusFilter, number>>>(
    async (signal) => {
      const counts = await Promise.all(
        STATUS_FILTERS.map(async (value) => {
          const result = await client.list(
            "ap",
            { partyId, hasUnallocated, status: value === "all" ? undefined : value },
            1,
            1,
            signal,
          );
          return result.ok ? [[value, result.data.meta.pagination.total_items]] : [];
        }),
      );
      return { ok: true, data: Object.fromEntries(counts.flat()) };
    },
    `counts/${partyId ?? ""}/${hasUnallocated ? 1 : 0}`,
  );
  return query.data ?? {};
}
