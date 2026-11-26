import { useCallback } from "react";
import { useHost } from "../host";
import type { ApiError } from "./result";

/**
 * Translates an API failure for display. The API sends no error code, so this goes by the status;
 * for the rest the API's own message is shown.
 */
export function useErrorMessage() {
  const { t } = useHost();

  return useCallback(
    (error: ApiError) => {
      if (error.code === "network_error") return t.errors.network;
      if (error.status === 429) {
        return error.retryAfter
          ? t.errors.rateLimited(error.retryAfter)
          : t.errors.rateLimitedGeneric;
      }
      if (error.status === 403) return t.errors.forbidden;
      if (error.status === 503) return t.errors.unavailable;
      // A failed validation without a field of its own: say what was wrong.
      const detail = error.details?.length === 1 ? error.details[0].message : undefined;
      return detail || error.message || t.errors.unexpected;
    },
    [t],
  );
}
