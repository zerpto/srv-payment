import type { Host } from "../host";
import { setFlash } from "./flash";

/**
 * Says something went well: the host's toast when it has one, otherwise a notice the next page
 * of this extension shows once (an older host passes no `notify`).
 */
export function announce(host: Pick<Host, "notify">, message: string) {
  if (host.notify) host.notify(message, "success");
  else setFlash(message);
}
