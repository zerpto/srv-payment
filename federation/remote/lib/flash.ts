/**
 * A one-shot notice carried across a navigation (after saving, the list shows "saved"). It lives
 * in memory only: the host keeps the extension mounted while moving between its pages, and a
 * reload simply drops it.
 */
let pending: string | null = null;

export function setFlash(message: string) {
  pending = message;
}

/** The notice set before the last navigation, once. */
export function takeFlash(): string | null {
  const message = pending;
  pending = null;
  return message;
}
