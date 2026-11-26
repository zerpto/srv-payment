import { PencilSquareIcon } from "@heroicons/react/16/solid";
import { CheckIcon, XCircleIcon } from "@heroicons/react/20/solid";
import { BanknotesIcon } from "@heroicons/react/24/outline";
import {
  Alert,
  Button,
  ConfirmDialog,
  DocAside,
  DocAsideSection,
  DocFigure,
  DocumentPage,
  FactRows,
  type RowMenuItem,
  TextLink,
} from "@zerpto/ui";
import { useState } from "react";
import type { ApiResult } from "../api/result";
import type { ApPayment } from "../api/types";
import { useClient } from "../api/use-client";
import { useErrorMessage } from "../api/use-error-message";
import { useCashAccounts, useCreditCards } from "../api/use-lookups";
import { usePaymentChain } from "../api/use-payment-chain";
import { useHost } from "../host";
import { takeFlash } from "../lib/flash";
import { newIdempotencyKey, shouldRotateIdempotencyKey } from "../lib/forms";
import { units } from "../lib/money";
import { announce } from "../lib/notify";
import { useBreadcrumbs } from "../lib/use-breadcrumbs";
import { useFormat } from "../lib/use-format";
import { paymentAccess } from "../permissions";
import { paths } from "../router";
import { ApAllocations } from "./ap-allocations";
import { ApplyPaymentDialog } from "./apply-payment-dialog";
import { JournalNumber } from "./journal-number";
import { ApPaymentFlow } from "./payment-flow";
import { SoonButton, SoonCard } from "./soon";
import { PaymentStatusBadge } from "./status-badge";
import { VendorLine } from "./vendor-line";

type Step = "confirm" | "cancel" | "void";

/**
 * A vendor payment as a document: header with the vendor, flow and figures; the bills it is
 * allocated to; the facts beside them. Read only: a draft is changed on its edit page.
 */
export function ApPaymentView({ payment, refetch }: { payment: ApPayment; refetch: () => void }) {
  const host = useHost();
  const { t: messages, permissions } = host;
  const t = messages.payments;
  const td = messages.doc;
  const tc = messages.common;
  const format = useFormat();
  const client = useClient();
  const errorMessage = useErrorMessage();
  const { manage } = paymentAccess(permissions, "ap");
  const [notice, setNotice] = useState<string | null>(takeFlash);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState<Step | null>(null);
  const [asking, setAsking] = useState<"cancel" | "void" | null>(null);
  const [applying, setApplying] = useState(false);
  // One key per step, kept for a retry after an unknown outcome.
  const [keys, setKeys] = useState<Record<Step, string>>(() => ({
    confirm: newIdempotencyKey(),
    cancel: newIdempotencyKey(),
    void: newIdempotencyKey(),
  }));

  const chain = usePaymentChain(
    payment.allocations.map((allocation) => allocation.invoice_id),
    payment.purchase_order_id,
  );
  const { cash_account_id: cashAccountId, credit_card_id: cardId } = payment.paid_via;
  const cashAccounts = useCashAccounts();
  const cards = useCreditCards(Boolean(cardId));
  const account = cashAccounts.data?.find((row) => row.id === cashAccountId);
  const card = cards.data?.find((row) => row.id === cardId);
  const source = account
    ? { name: account.name, number: account.account_number, bank: account.bank_name }
    : card
      ? { name: card.name, number: card.card_number, bank: card.bank_name }
      : null;
  const downOrder = chain?.orders?.find((order) => order.id === payment.purchase_order_id);

  const money = (value: string | bigint) => format.money(value, payment.currency);
  const title = t.detailTitle(money(payment.amount));
  const unapplied = units(payment.unallocated_amount);
  const bills = payment.allocations.flatMap((allocation) => {
    const bill = chain?.bills.get(allocation.invoice_id);
    return bill ? [bill] : [];
  });
  /** How many of the bills are paid in full; only said when every one could be read. */
  const settled = bills.filter((bill) => units(bill.amount_due) === 0n).length;
  const billNote = [
    unapplied > 0n ? t.unapplied(money(unapplied)) : td.fullyApplied,
    payment.status === "posted" && bills.length > 0 && bills.length === payment.allocations.length
      ? settled === bills.length
        ? td.allSettled
        : td.someSettled(settled, bills.length - settled)
      : null,
  ]
    .filter(Boolean)
    .join(" · ");
  const method = payment.method ? t.methods[payment.method] : cardId ? t.creditCard : null;

  useBreadcrumbs([
    { label: messages.title },
    { label: messages.ledgers.ap.title, href: paths.list("ap") },
    { label: payment.reference ?? format.day(payment.payment_date) },
  ]);

  async function act(step: Step) {
    setBusy(step);
    setError(null);
    const result: ApiResult<ApPayment> = await client.stepAp(payment.id, step, keys[step]);
    setBusy(null);
    if (!result.ok) {
      if (shouldRotateIdempotencyKey(result)) {
        setKeys((all) => ({ ...all, [step]: newIdempotencyKey() }));
      }
      setError(errorMessage(result));
      return false;
    }
    setKeys((all) => ({ ...all, [step]: newIdempotencyKey() }));
    announce(host, t.actionDone[step]);
    // Reloading remounts this view, which takes the notice a host without toasts left.
    refetch();
    return true;
  }

  const draft = manage && payment.status === "draft";
  const posted = manage && payment.status === "posted";
  const action = draft ? (
    <Button loading={busy === "confirm"} onClick={() => act("confirm")}>
      <CheckIcon aria-hidden="true" className="size-4" />
      {t.confirmPayment}
    </Button>
  ) : posted && unapplied > 0n ? (
    <Button onClick={() => setApplying(true)}>
      <BanknotesIcon aria-hidden="true" className="size-4" />
      {t.applyToBills}
    </Button>
  ) : undefined;
  const menu: RowMenuItem[] | undefined = draft
    ? [
        {
          label: t.cancelPayment,
          icon: XCircleIcon,
          tone: "danger",
          onClick: () => setAsking("cancel"),
        },
      ]
    : posted
      ? [
          {
            label: t.voidPayment,
            icon: XCircleIcon,
            tone: "danger",
            onClick: () => setAsking("void"),
          },
        ]
      : undefined;

  return (
    <>
      <DocumentPage
        icon={BanknotesIcon}
        kind={td.kind}
        title={title}
        pills={<PaymentStatusBadge status={payment.status} />}
        action={action}
        tools={
          draft ? (
            <TextLink href={paths.edit("ap", payment.id)} variant="secondary">
              <PencilSquareIcon aria-hidden="true" className="size-4" />
              {tc.edit}
            </TextLink>
          ) : payment.status === "posted" ? (
            <SoonButton hint={messages.soon.remittanceHint}>{messages.soon.remittance}</SoonButton>
          ) : undefined
        }
        onPrint={() => window.print()}
        menu={menu}
        party={<VendorLine id={payment.vendor_id} currency={payment.currency} />}
        flow={
          <ApPaymentFlow
            chain={chain}
            payment={{
              id: payment.id,
              label: payment.reference ?? t.status[payment.status],
              posted: payment.status === "posted",
            }}
          />
        }
        figures={
          <>
            <DocFigure
              label={payment.status === "posted" ? td.amountPaid : t.amount}
              value={money(payment.amount)}
              note={method ?? undefined}
            />
            <DocFigure
              label={td.bills}
              value={td.billCount(payment.allocations.length)}
              note={billNote}
            />
            {source && (
              <DocFigure
                size="md"
                label={td.paidFrom}
                value={source.name}
                note={[source.bank, source.number].filter(Boolean).join(" · ") || undefined}
              />
            )}
            <DocFigure
              label={t.paymentDate}
              value={format.day(payment.payment_date)}
              note={payment.reference ?? undefined}
            />
          </>
        }
        main={
          <>
            {notice && (
              <Alert tone="info">
                <span className="flex items-center justify-between gap-3">
                  {notice}
                  <button
                    type="button"
                    onClick={() => setNotice(null)}
                    className="text-xs underline underline-offset-2"
                  >
                    {tc.dismiss}
                  </button>
                </span>
              </Alert>
            )}
            {error && <Alert>{error}</Alert>}
            <ApAllocations payment={payment} chain={chain} removable={posted} onRemoved={refetch} />
            <SoonCard title={messages.soon.files} note={messages.soon.filesNote} />
          </>
        }
        after={<SoonCard title={messages.soon.activity} note={messages.soon.activityNote} />}
        aside={
          <DocAside title={td.about}>
            <DocAsideSection title={td.payment}>
              <FactRows
                rows={[
                  [t.paymentDate, format.day(payment.payment_date)],
                  [t.method, method ?? "—"],
                  [t.reference, payment.reference ?? "—"],
                  [td.currency, payment.currency],
                  [td.recordedAt, format.dateTime(payment.created_at)],
                ]}
              />
            </DocAsideSection>
            {source && (
              <DocAsideSection title={td.paidFrom}>
                <p className="text-sm font-medium text-zinc-900 dark:text-white">
                  {[source.bank, source.name].filter(Boolean).join(" · ")}
                </p>
                {source.number && (
                  <p className="font-mono text-xs text-zinc-500 dark:text-zinc-400">
                    {source.number}
                  </p>
                )}
              </DocAsideSection>
            )}
            {payment.purchase_order_id && (
              <DocAsideSection title={t.downPaymentFor}>
                <p className="font-mono text-xs break-all text-zinc-900 dark:text-white">
                  {downOrder?.number ?? payment.purchase_order_id}
                </p>
              </DocAsideSection>
            )}
            {payment.journal_entry_id && (
              <DocAsideSection title={t.journalEntry}>
                <JournalNumber id={payment.journal_entry_id} />
              </DocAsideSection>
            )}
          </DocAside>
        }
      />

      <ConfirmDialog
        open={asking !== null}
        onClose={() => setAsking(null)}
        title={asking === "void" ? t.voidTitle : t.cancelTitle}
        description={asking === "void" ? t.voidBody : t.cancelBody}
        confirmLabel={asking === "void" ? t.voidPayment : t.cancelPayment}
        onConfirm={() => act(asking === "void" ? "void" : "cancel")}
      />
      {applying && (
        <ApplyPaymentDialog
          paymentId={payment.id}
          vendorId={payment.vendor_id}
          currency={payment.currency}
          unallocated={payment.unallocated_amount}
          onClose={() => setApplying(false)}
          onApplied={refetch}
        />
      )}
    </>
  );
}
