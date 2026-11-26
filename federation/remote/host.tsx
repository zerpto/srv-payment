/** What the host passes to `Routes`, and this language's texts, for the screens below it. */
import type { ExtensionRoutesProps } from "@zerpto/ui/extension";
import { createContext, useContext } from "react";
import type { Messages } from "./messages";

export type Host = Pick<
  ExtensionRoutesProps,
  | "path"
  | "search"
  | "locale"
  | "permissions"
  | "navigate"
  | "Link"
  | "apiFetch"
  | "notify"
  | "setBreadcrumbs"
> & { t: Messages };

const HostContext = createContext<Host | null>(null);

export const HostProvider = HostContext.Provider;

export function useHost() {
  const host = useContext(HostContext);
  if (!host) throw new Error("This component only renders inside the extension's Routes.");
  return host;
}
