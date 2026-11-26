import { Badge } from "@zerpto/ui";
import type { ApPaymentStatus } from "../api/types";
import { useHost } from "../host";

const tones = {
  draft: "neutral",
  posted: "success",
  cancelled: "neutral",
  void: "warning",
} as const;

/** The state of a vendor payment. Customer payments are posted when recorded and have none. */
export function PaymentStatusBadge({ status }: { status: ApPaymentStatus }) {
  const { t } = useHost();
  return (
    <Badge tone={tones[status]} dot>
      {t.payments.status[status]}
    </Badge>
  );
}
