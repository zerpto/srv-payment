import { BanknotesIcon } from "@heroicons/react/24/outline";
import { Alert, Button, Dialog, DialogActions, TextField } from "@zerpto/ui";
import { useState } from "react";
import { useClient } from "../api/use-client";
import { useErrorMessage } from "../api/use-error-message";
import { useOpenInvoices } from "../api/use-lookups";
import { useHost } from "../host";
import { newIdempotencyKey, shouldRotateIdempotencyKey } from "../lib/forms";
import { min, parseUnits, sum, toDecimal, units } from "../lib/money";
import { announce } from "../lib/notify";
import { useFormat } from "../lib/use-format";

/**
 * Applies what is left of a vendor payment (a down payment, or an overpayment) to posted bills of
 * the same vendor, with a separate amount for each. Mount only while open.
 */
export function ApplyPaymentDialog({
  paymentId,
  vendorId,
  currency,
  unallocated,
  onClose,
  onApplied,
}: {
  paymentId: string;
  vendorId: string;
  currency: string;
  unallocated: string;
  onClose: () => void;
  onApplied: () => void;
}) {
  const host = useHost();
  const t = host.t.payments;
  const tc = host.t.common;
  const client = useClient();
  const errorMessage = useErrorMessage();
  const format = useFormat();
  const [amounts, setAmounts] = useState<Record<string, string>>({});
  const [key, setKey] = useState(newIdempotencyKey);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const invoices = useOpenInvoices("ap", vendorId, currency);
  const open = invoices.open;

  const total = sum(Object.values(amounts));
  const left = units(unallocated) - total;
  const over = left < 0n;
  const rowOver = (id: string, due: string) => units(amounts[id]) > units(due);
  const unreadable = Object.values(amounts).some(
    (value) => value.trim() !== "" && parseUnits(value) === null,
  );
  const entries = open.filter((bill) => units(amounts[bill.id]) > 0n);
  const valid =
    entries.length > 0 &&
    !over &&
    !unreadable &&
    entries.every((bill) => !rowOver(bill.id, bill.amount_due));

  // Fill a bill with as much as it owes, up to what the payment has left.
  function fill(id: string, due: string) {
    const room = units(unallocated) - total + units(amounts[id]);
    const value = min(room, units(due));
    setAmounts((all) => ({ ...all, [id]: value > 0n ? toDecimal(value) : "" }));
  }

  async function submit() {
    if (!valid) return;
    setPending(true);
    setError(null);
    const result = await client.allocateAp(
      paymentId,
      entries.map((bill) => ({
        invoice_id: bill.id,
        amount: toDecimal(units(amounts[bill.id])),
      })),
      key,
    );
    setPending(false);
    if (!result.ok) {
      if (shouldRotateIdempotencyKey(result)) setKey(newIdempotencyKey());
      setError(errorMessage(result));
      return;
    }
    announce(host, t.appliedToast);
    onApplied();
    onClose();
  }

  return (
    <Dialog
      open
      onClose={pending ? () => {} : onClose}
      icon={BanknotesIcon}
      title={t.applyToBillsTitle}
      description={t.applyToBillsBody(format.money(unallocated, currency))}
      size="lg"
    >
      <div className="space-y-4">
        {error && <Alert>{error}</Alert>}
        {invoices.isPending ? (
          <div
            aria-busy="true"
            className="h-24 animate-pulse rounded-xl bg-zinc-100 dark:bg-white/5"
          />
        ) : invoices.error ? (
          <Alert>{errorMessage(invoices.error)}</Alert>
        ) : open.length === 0 ? (
          <p className="rounded-xl bg-zinc-50 px-4 py-6 text-center text-sm text-zinc-500 dark:bg-white/5 dark:text-zinc-400">
            {t.noOpenBills(currency)}
          </p>
        ) : (
          <ul className="max-h-80 divide-y divide-zinc-200 overflow-y-auto rounded-xl ring-1 ring-zinc-200 ring-inset dark:divide-white/10 dark:ring-white/10">
            {open.map((bill) => (
              <li key={bill.id} className="flex flex-wrap items-center gap-x-4 gap-y-2 px-4 py-3">
                <div className="min-w-0 flex-1">
                  <p className="text-sm font-medium text-zinc-900 dark:text-white">{bill.number}</p>
                  <p className="text-xs text-zinc-500 dark:text-zinc-400">
                    {t.due} {format.day(bill.due_date)} · {t.owed}{" "}
                    {format.money(bill.amount_due, bill.currency)}
                  </p>
                </div>
                <div className="flex items-center gap-2">
                  <div className="w-32">
                    <TextField
                      compact
                      align="right"
                      label={`${bill.number} · ${t.applyAmount}`}
                      placeholder={t.applyAmount}
                      inputMode="decimal"
                      value={amounts[bill.id] ?? ""}
                      error={rowOver(bill.id, bill.amount_due) ? t.owed : undefined}
                      onChange={(event) =>
                        setAmounts((all) => ({ ...all, [bill.id]: event.target.value }))
                      }
                    />
                  </div>
                  <Button variant="ghost" size="sm" onClick={() => fill(bill.id, bill.amount_due)}>
                    {t.payInFull}
                  </Button>
                </div>
              </li>
            ))}
          </ul>
        )}
        <p
          className={`text-sm ${over ? "text-danger-600 dark:text-danger-400" : "text-zinc-600 dark:text-zinc-400"}`}
        >
          {t.unallocatedBalance}:{" "}
          <span className="font-semibold tabular-nums">{format.money(left, currency)}</span>
        </p>
        <DialogActions>
          <Button variant="secondary" onClick={onClose} disabled={pending}>
            {tc.cancel}
          </Button>
          <Button onClick={submit} loading={pending} disabled={!valid}>
            {t.applySubmit}
          </Button>
        </DialogActions>
      </div>
    </Dialog>
  );
}
