/** One problem of a failed validation (422): the request field at fault (null for the whole body). */
export type ErrorDetail = { field: string | null; message: string };

/** Normalized failure. Branch on `status` (and `details`); show `useErrorMessage()` to users. */
export type ApiError = {
  ok: false;
  /** `network_error` when no answer came, otherwise `api_error`. */
  code: "network_error" | "api_error";
  /** The API's own message (English, may change). */
  message: string;
  status?: number;
  /** What was wrong, per request field (a 422). */
  details?: ErrorDetail[];
  retryAfter?: number;
};

export type ApiResult<T = undefined> = { ok: true; data: T } | ApiError;

/** The `{ data, meta }` of a successful list. */
export type Listed<T, M> = { data: T[]; meta: M };

type ErrorEnvelope = {
  error: { message: string; request_id?: string; details?: ErrorDetail[] };
};

function isErrorEnvelope(value: unknown): value is ErrorEnvelope {
  return (
    typeof value === "object" &&
    value !== null &&
    "error" in value &&
    typeof (value as ErrorEnvelope).error?.message === "string"
  );
}

async function toError(response: Response): Promise<ApiError> {
  const body: unknown = await response.json().catch(() => undefined);
  const envelope = isErrorEnvelope(body) ? body.error : undefined;
  return {
    ok: false,
    code: "api_error",
    status: response.status,
    message: envelope?.message ?? "",
    details: envelope?.details?.length ? envelope.details : undefined,
    retryAfter: Number(response.headers.get("Retry-After")) || undefined,
  };
}

/**
 * Sends a request through the host's `apiFetch` and normalizes the answer: the parsed body of a
 * success (`undefined` for a `204`), an `ApiError` for an API error or when no answer came.
 */
export async function send<T>(
  apiFetch: (path: string, init?: RequestInit) => Promise<Response>,
  path: string,
  init?: RequestInit,
): Promise<ApiResult<T>> {
  let response: Response;
  try {
    response = await apiFetch(path, init);
  } catch {
    return { ok: false, code: "network_error", message: "" };
  }
  if (!response.ok) return toError(response);
  if (response.status === 204) return { ok: true, data: undefined as T };
  return { ok: true, data: (await response.json()) as T };
}
