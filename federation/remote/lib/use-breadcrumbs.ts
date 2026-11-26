import type { ExtensionCrumb } from "@zerpto/ui/extension";
import { useEffect } from "react";
import { useHost } from "../host";

/**
 * Sets the host's breadcrumb trail (after "Dashboard") while the calling page is shown, and hands
 * it back to the host's URL guess when the page goes away. Does nothing on a host without
 * `setBreadcrumbs`. An inline array is fine: it is only sent again when a label or link changes.
 */
export function useBreadcrumbs(crumbs: ExtensionCrumb[]) {
  const { setBreadcrumbs } = useHost();
  const signature = JSON.stringify(crumbs.map((crumb) => [crumb.label, crumb.href ?? null]));
  useEffect(() => {
    if (!setBreadcrumbs) return;
    const trail = (JSON.parse(signature) as [string, string | null][]).map(([label, href]) =>
      href === null ? { label } : { label, href },
    );
    setBreadcrumbs(trail);
    return () => setBreadcrumbs(null);
  }, [signature, setBreadcrumbs]);
}
