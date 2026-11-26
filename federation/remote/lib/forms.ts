import type { ApiError } from "../api/result";

export function newIdempotencyKey() {
  return crypto.randomUUID();
}

/**
 * Idempotency keys may only be reused to retry the *same* request after an unknown outcome
 * (network error, 5xx). A 4xx is a final answer, so the user's corrected resubmission needs a
 * fresh key.
 */
export function shouldRotateIdempotencyKey(error: ApiError) {
  return error.status !== undefined && error.status < 500;
}
