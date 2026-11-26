import { useEffect, useRef, useState } from "react";
import type { ApiError, ApiResult } from "./result";

/**
 * Loads something when the page opens and again when `key` changes (or `refetch` is called).
 * `load` may change between renders without reloading: only `key` and `enabled` do. A failure is
 * an `ApiError` (check `status`). Idle while `enabled` is false.
 */
export function useRemote<T>(
  load: (signal: AbortSignal) => Promise<ApiResult<T>>,
  key: string,
  enabled = true,
) {
  const [attempt, setAttempt] = useState(0);
  const [settled, setSettled] = useState<{ id: string; result: ApiResult<T> } | null>(null);
  const loadRef = useRef(load);
  loadRef.current = load;
  const id = `${key}#${attempt}`;

  useEffect(() => {
    if (!enabled) return;
    const controller = new AbortController();
    loadRef.current(controller.signal).then((result) => {
      if (!controller.signal.aborted) setSettled({ id, result });
    });
    return () => controller.abort();
  }, [id, enabled]);

  const current = enabled && settled?.id === id ? settled.result : null;
  const error: ApiError | null = current && !current.ok ? current : null;
  return {
    data: current?.ok ? current.data : undefined,
    error,
    isPending: enabled && current === null,
    isError: error !== null,
    isSuccess: current?.ok === true,
    refetch: () => setAttempt((count) => count + 1),
  };
}
