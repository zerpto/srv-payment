import { useMemo, useRef } from "react";
import { useHost } from "../host";
import { createClient } from "./client";

/**
 * The API calls, bound to the host's `apiFetch`. The client stays the same object for the life of
 * the page (hooks list it as a dependency), and always calls the latest `apiFetch`.
 */
export function useClient() {
  const { apiFetch } = useHost();
  const latest = useRef(apiFetch);
  latest.current = apiFetch;
  return useMemo(() => createClient((path, init) => latest.current(path, init)), []);
}
