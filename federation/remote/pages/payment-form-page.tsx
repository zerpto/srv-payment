import { BanknotesIcon } from "@heroicons/react/24/outline";
import { CheckIcon } from "@heroicons/react/20/solid";
import {
  Alert,
  Badge,
  Button,
  ComboboxField,
  DocAside,
  DocAsideSection,
  DocCard,
  DocFigure,
  DocumentPage,
  type EditableColumn,
  EditableTable,
  FactRows,
  LockedSource,
  LockedSourceList,
  MoneyField,
  PageContainer,
  QueryError,
  SegmentedControl,
  SelectField,
  TableTotals,
  TextField,
} from "@zerpto/ui";
import { type FormEvent, useState } from "react";
import type { ApiError } from "../api/result";
import {
  AP_METHODS,
  AR_METHODS,
  type ApPayment,
  type ApPaymentInput,
  type Invoice,
  type Ledger,
  type Method,
} from "../api/types";
import { useClient } from "../api/use-client";
import { useErrorMessage } from "../api/use-error-message";
import {
  useApPayment,
  useCashAccounts,
  useCreditCards,
  useCurrencies,
  useInvoice,
  useOpenInvoices,
  useParty,
  usePurchaseOrders,
  useVendorBankAccounts,
} from "../api/use-lookups";
import { usePaymentChain } from "../api/use-payment-chain";
import { TABLE_BODY } from "../components/data-card";
import { ApPaymentFlow, FromBillFlow, FromInvoiceFlow } from "../components/payment-flow";
import { RichPartyPicker } from "../components/rich-party-picker";
import { SoonBadge, SoonCard } from "../components/soon";
import { CustomerLine, VendorLine } from "../components/vendor-line";
import { useHost } from "../host";
import { setFlash } from "../lib/flash";
import { today } from "../lib/format";
import { newIdempotencyKey, shouldRotateIdempotencyKey } from "../lib/forms";
import { min, parseUnits, sum, toDecimal, units } from "../lib/money";
import { announce } from "../lib/notify";
import { useBreadcrumbs } from "../lib/use-breadcrumbs";
import { useFormat } from "../lib/use-format";
import { paymentAccess } from "../permissions";
import { paths } from "../router";

/** A vendor payment over this (in rupiah) needs approval in the design; the API has no approval yet. */
const APPROVAL_LIMIT = "10000000";

/**
 * `/payment/{ar|ap}/new` records a payment and applies it to open documents; with `?bill=` (vendor)
 * or `?invoice=` (customer) it starts from that document, which stays fixed. `/payment/ap/{id}/edit`
 * changes a draft vendor payment. A customer payment is posted as it is recorded; a vendor payment
 * is saved as a draft, or saved and posted in one step.
 */
export function PaymentFormPage({
  ledger,
  id,
  search,
}: {
  ledger: Ledger;
  id?: string;
  search: string;
}) {
  const { permissions } = useHost();
  if (!paymentAccess(permissions, ledger).manage) {
    return (
      <PageContainer>
        <QueryError error={{ status: 403 }} onRetry={() => {}} />
      </PageContainer>
    );
  }
  if (id) return <EditDraft ledger={ledger} id={id} />;
  const source = new URLSearchParams(search).get(ledger === "ap" ? "bill" : "invoice");
  return source ? (
    <FromSource ledger={ledger} sourceId={source} />
  ) : (
    <PaymentForm ledger={ledger} />
  );
}

function Loading() {
  return (
    <div aria-busy="true" className="h-96 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5" />
  );
}

/** Reads the document the new payment starts from, then opens the form with it fixed. */
function FromSource({ ledger, sourceId }: { ledger: Ledger; sourceId: string }) {
  const { t } = useHost();
  const query = useInvoice(ledger, sourceId);
  const invoice = query.data;
  if (invoice && (invoice.status === "posted" || invoice.status === "partially_paid")) {
    return <PaymentForm ledger={ledger} source={invoice} />;
  }
  return (
    <PageContainer>
      {query.error ? (
        <QueryError error={query.error} onRetry={query.refetch} />
      ) : !invoice ? (
        <Loading />
      ) : (
        <Alert tone="info">{t.payments.sourceNotOpen}</Alert>
      )}
    </PageContainer>
  );
}

/** The edit page of a payment that can't be changed: why, and the way back to the payment. */
function EditBlocked({ ledger, id, message }: { ledger: Ledger; id: string; message: string }) {
  const { t, Link } = useHost();
  return (
    <PageContainer>
      <Alert tone="info">
        {message}{" "}
        <Link href={paths.payment(ledger, id)} className="underline underline-offset-2">
          {t.payments.openPayment}
        </Link>
      </Alert>
    </PageContainer>
  );
}

function EditDraft({ ledger, id }: { ledger: Ledger; id: string }) {
  const { t } = useHost();
  const query = useApPayment(ledger === "ap" ? id : undefined);
  // A customer payment is posted when recorded: there is never a draft to change.
  if (ledger === "ar")
    return <EditBlocked ledger="ar" id={id} message={t.payments.notEditableAr} />;
  if (query.data?.status === "draft") return <PaymentForm ledger="ap" draft={query.data} />;
  if (query.data) return <EditBlocked ledger="ap" id={id} message={t.payments.notDraft} />;
  return (
    <PageContainer>
      {query.error ? <QueryError error={query.error} onRetry={query.refetch} /> : <Loading />}
    </PageContainer>
  );
}

/** The bar of a draft vendor payment, as saved. */
function DraftFlow({ draft }: { draft: ApPayment }) {
  const { t } = useHost();
  const chain = usePaymentChain(
    draft.allocations.map((allocation) => allocation.invoice_id),
    draft.purchase_order_id,
  );
  return (
    <ApPaymentFlow
      chain={chain}
      payment={{ id: draft.id, label: draft.reference ?? t.payments.status.draft, posted: false }}
    />
  );
}

type Source = "account" | "card";

/** The request fields a validation error (422) may name, and where the form shows them. */
type FieldName = "party" | "date" | "currency" | "amount" | "account" | "card";

const FIELDS: Record<string, FieldName> = {
  customer_id: "party",
  vendor_id: "party",
  payment_date: "date",
  currency: "currency",
  amount: "amount",
  cash_account_id: "account",
  "paid_via.cash_account_id": "account",
  "paid_via.credit_card_id": "card",
};

/** Cash is paid from a cash box, a transfer from a bank account or wallet; else either. */
function suitsMethod(kind: string, method: Method) {
  if (method === "cash") return kind === "cash";
  if (method === "bank_transfer") return kind !== "cash";
  return true;
}

/** A typed allocation that is neither empty nor an amount of zero or more. */
const unreadable = (text: string | undefined) => {
  const value = (text ?? "").trim();
  if (value === "") return false;
  const parsed = parseUnits(value);
  return parsed === null || parsed < 0n;
};

function PaymentForm({
  ledger,
  draft,
  source,
}: {
  ledger: Ledger;
  /** The draft vendor payment being edited. */
  draft?: ApPayment;
  /** The bill or invoice the payment starts from: it and its party stay fixed. */
  source?: Invoice;
}) {
  const host = useHost();
  const { t: messages, navigate } = host;
  const t = messages.payments;
  const td = messages.doc;
  const texts = messages.ledgers[ledger];
  const tc = messages.common;
  const client = useClient();
  const errorMessage = useErrorMessage();
  const format = useFormat();
  const ap = ledger === "ap";
  const fixed = Boolean(draft || source);

  const [partyId, setPartyId] = useState(
    draft?.vendor_id ?? (ap ? source?.vendor_id : source?.customer_id) ?? "",
  );
  const [paymentDate, setPaymentDate] = useState(draft?.payment_date ?? today());
  const [currencyChoice, setCurrencyChoice] = useState(draft?.currency ?? source?.currency ?? "");
  const [method, setMethod] = useState<Method>(draft?.method ?? "bank_transfer");
  const [reference, setReference] = useState(draft?.reference ?? "");
  const [payFrom, setPayFrom] = useState<Source>(
    draft?.paid_via.credit_card_id ? "card" : "account",
  );
  const [cashAccountId, setCashAccountId] = useState(draft?.paid_via.cash_account_id ?? "");
  const [creditCardId, setCreditCardId] = useState(draft?.paid_via.credit_card_id ?? "");
  const [allocations, setAllocations] = useState<Record<string, string>>(() =>
    draft
      ? Object.fromEntries(draft.allocations.map((row) => [row.invoice_id, row.amount]))
      : source
        ? { [source.id]: source.amount_due }
        : {},
  );
  const [amountOverride, setAmountOverride] = useState<string | null>(
    draft?.amount ?? source?.amount_due ?? null,
  );
  const [purchaseOrderId, setPurchaseOrderId] = useState(draft?.purchase_order_id ?? "");
  const [idempotencyKey, setIdempotencyKey] = useState(newIdempotencyKey);
  const [formError, setFormError] = useState<string | null>(null);
  const [fieldErrors, setFieldErrors] = useState<Partial<Record<FieldName, string>>>({});
  const [pending, setPending] = useState<"save" | "post" | null>(null);

  const cashAccounts = useCashAccounts();
  const cards = useCreditCards(ap);
  const currencies = useCurrencies();
  const activeAccounts = (cashAccounts.data ?? []).filter((row) => row.status === "active");
  // Until the user picks one, the currency of the first account (the usual home currency).
  const currency = currencyChoice || activeAccounts[0]?.currency || "";
  const decimals = currencies.data?.find((row) => row.code === currency)?.decimals ?? 2;
  const invoices = useOpenInvoices(ledger, partyId || undefined, currency);
  const party = useParty(ledger, partyId || undefined).data;
  const bankAccounts = useVendorBankAccounts(ap && partyId ? partyId : undefined).data;
  const payee = bankAccounts?.find((row) => row.primary) ?? bankAccounts?.[0];
  // A vendor payment with no bills is a down payment, optionally for one purchase order.
  const orders = usePurchaseOrders(ap && partyId ? partyId : undefined);

  // What the table lists: the party's open documents. A draft keeps the documents it was made for,
  // and a payment from a source keeps that one, so nothing is added to or taken off them.
  const drafted = new Set((draft?.allocations ?? []).map((row) => row.invoice_id));
  const all: Invoice[] = [
    ...invoices.open,
    ...(invoices.data ?? []).filter(
      (invoice) =>
        drafted.has(invoice.id) &&
        invoice.currency === currency &&
        !invoices.open.some((open) => open.id === invoice.id),
    ),
  ];
  const rows = draft
    ? all.filter((invoice) => drafted.has(invoice.id))
    : source
      ? all.filter((invoice) => invoice.id === source.id)
      : all;

  const orderOptions = [
    { value: "", label: td.none },
    ...(orders.data ?? [])
      .filter((order) => order.status !== "cancelled" && order.status !== "closed")
      .map((order) => ({
        value: order.id,
        label: order.number,
        description: format.money(order.total, order.currency),
      })),
  ];
  const suited = activeAccounts.filter((row) => suitsMethod(row.kind, method));
  const accountOptions = (suited.length > 0 ? suited : activeAccounts).map((row) => ({
    value: row.id,
    label: [row.name, row.account_number].filter(Boolean).join(" · "),
    description: row.currency,
  }));
  const cardOptions = (cards.data ?? [])
    .filter((row) => row.status === "active")
    .map((row) => ({
      value: row.id,
      label: [row.name, row.card_number].filter(Boolean).join(" · "),
      description: row.currency,
    }));
  const currencyOptions =
    currencies.data && currencies.data.length > 0
      ? currencies.data.map((row) => ({ value: row.code, label: `${row.code} · ${row.name}` }))
      : currency
        ? [{ value: currency, label: currency }]
        : [];
  const methods = ledger === "ar" ? AR_METHODS : AP_METHODS;

  const byCard = ap && payFrom === "card";
  const money = (value: bigint) => format.money(value, currency || "XXX");
  const allocated = sum(Object.values(allocations));
  const amountText = amountOverride ?? (allocated === 0n ? "" : toDecimal(allocated));
  const amount = units(amountText);
  const unallocated = amount - allocated;
  const openTotal = sum(rows.map((row) => row.amount_due));
  const applied = rows.filter((row) => units(allocations[row.id]) > 0n);
  const needsApproval = ap && currency === "IDR" && amount > units(APPROVAL_LIMIT);
  const rowError = (row: Invoice) =>
    unreadable(allocations[row.id])
      ? t.invalidAmount
      : units(allocations[row.id]) > units(row.amount_due)
        ? t.overOwed
        : undefined;

  function resetAllocations() {
    setAllocations({});
    setAmountOverride(null);
  }

  /** Spreads the typed amount over the documents, the one due first. */
  function allocate() {
    let left = amount;
    const next: Record<string, string> = {};
    for (const row of [...rows].sort((a, b) => a.due_date.localeCompare(b.due_date))) {
      const take = min(left, units(row.amount_due));
      if (take <= 0n) continue;
      next[row.id] = toDecimal(take);
      left -= take;
    }
    setAllocations(next);
  }

  function changeMethod(next: Method) {
    setMethod(next);
    const account = activeAccounts.find((row) => row.id === cashAccountId);
    if (account && !suitsMethod(account.kind, next)) setCashAccountId("");
  }

  function showApiError(error: ApiError) {
    const fields: Partial<Record<FieldName, string>> = {};
    for (const detail of error.details ?? []) {
      const field = detail.field ? FIELDS[detail.field] : undefined;
      if (field) fields[field] = detail.message;
    }
    setFieldErrors(fields);
    setFormError(errorMessage(error));
  }

  /** `post`: also confirm the vendor payment once it is saved. */
  async function submit(post: boolean) {
    if (pending) return;
    setFormError(null);
    const fields: Partial<Record<FieldName, string>> = {};
    if (!partyId) fields.party = t.partyRequired;
    if (!paymentDate) fields.date = t.dateRequired;
    if (byCard ? !creditCardId : !cashAccountId) {
      fields[byCard ? "card" : "account"] = byCard ? t.cardRequired : t.accountRequired;
    }
    if (parseUnits(amountText) === null || amount <= 0n) fields.amount = t.amountRequired;
    setFieldErrors(fields);

    if (Object.keys(fields).length > 0) return;
    // Saving replaces the whole list: never drop an allocation whose document is not on screen.
    const missing = Object.entries(allocations).some(
      ([id, value]) => units(value) > 0n && !rows.some((row) => row.id === id),
    );
    if (missing) return setFormError(t.documentsNotLoaded);
    if (rows.some((row) => rowError(row))) return setFormError(t.overDue);
    // Customers pay invoices; a vendor payment may also stand alone as a down payment.
    if (applied.length === 0 && ledger === "ar") return setFormError(t.allocationsRequired);
    if (allocated > amount) return setFormError(t.overApplied);

    const shares = applied.map((row) => ({
      invoice_id: row.id,
      amount: toDecimal(units(allocations[row.id])),
    }));
    const common = {
      payment_date: paymentDate,
      currency,
      amount: toDecimal(amount),
      reference: reference.trim() || null,
    };
    setPending(post ? "post" : "save");
    let result;
    if (ledger === "ar") {
      result = await client.createAr(
        {
          ...common,
          customer_id: partyId,
          method,
          cash_account_id: cashAccountId,
          allocations: shares,
        },
        idempotencyKey,
      );
    } else {
      const body: ApPaymentInput = {
        ...common,
        vendor_id: partyId,
        // A card payment has no method.
        method: byCard ? null : (method as Exclude<Method, "card">),
        paid_via: byCard ? { credit_card_id: creditCardId } : { cash_account_id: cashAccountId },
        purchase_order_id: shares.length === 0 && purchaseOrderId ? purchaseOrderId : null,
        allocations: shares,
      };
      result = draft
        ? await client.updateAp(draft.id, body)
        : await client.createAp(body, idempotencyKey);
    }

    if (!result.ok) {
      setPending(null);
      if (shouldRotateIdempotencyKey(result)) setIdempotencyKey(newIdempotencyKey());
      showApiError(result);
      return;
    }
    const id = result.data.id;
    if (post) {
      const confirmed = await client.stepAp(id, "confirm", newIdempotencyKey());
      if (confirmed.ok) {
        announce(host, t.actionDone.confirm);
      } else {
        // The draft is saved: its page says why it was not posted, and can post it.
        const notice = t.savedNotConfirmed(errorMessage(confirmed));
        if (host.notify) host.notify(notice, "error");
        else setFlash(notice);
      }
    } else {
      announce(host, draft ? t.updated : ap ? t.draftSaved : t.recorded);
    }
    setPending(null);
    navigate(paths.payment(ledger, id));
  }

  /** Enter in a field does what the safe button does: save a draft, or record a receipt. */
  function onSubmit(event: FormEvent) {
    event.preventDefault();
    submit(false);
  }

  const back = draft ? paths.payment("ap", draft.id) : paths.list(ledger);
  const title = draft ? t.editTitle : texts.newTitle;
  useBreadcrumbs([
    { label: messages.title },
    { label: texts.title, href: paths.list(ledger) },
    ...(draft ? [{ label: draft.reference ?? format.day(draft.payment_date), href: back }] : []),
    { label: draft ? tc.edit : title },
  ]);

  const plain = (value: React.ReactNode) => <span className="block px-3 py-2">{value}</span>;
  const documentLabel = ap ? td.bill : td.invoice;
  const columns: EditableColumn<Invoice>[] = [
    {
      id: "document",
      header: documentLabel,
      frozen: true,
      cell: ({ row }) => (
        <span className="block py-2 pr-3 font-mono font-medium">{row.number}</span>
      ),
    },
    {
      id: "date",
      header: t.date,
      cell: ({ row }) => plain(format.day(row.invoice_date)),
    },
    {
      id: "due",
      header: t.due,
      cell: ({ row }) =>
        plain(
          <span
            className={row.due_date < today() ? "text-danger-700 dark:text-danger-400" : undefined}
          >
            {format.day(row.due_date)}
          </span>,
        ),
    },
    {
      id: "total",
      header: td.invoiceTotal,
      align: "right",
      cell: ({ row }) => plain(format.money(row.total, row.currency)),
    },
    {
      id: "owed",
      header: t.owed,
      align: "right",
      cell: ({ row }) => plain(format.money(row.amount_due, row.currency)),
    },
    {
      id: "amount",
      header: t.applyAmount,
      align: "right",
      className: "w-52",
      cell: ({ row }) => (
        <MoneyField
          seamless
          placeholder="0"
          label={`${row.number} · ${t.applyAmount}`}
          currency={currency}
          decimals={decimals}
          value={allocations[row.id] ?? ""}
          error={rowError(row)}
          onChange={(value) => setAllocations((current) => ({ ...current, [row.id]: value }))}
        />
      ),
    },
  ];

  const note = (text: string) => (
    <p className="px-5 pb-5 text-sm text-zinc-500 dark:text-zinc-400">{text}</p>
  );
  const sourceMeta = (invoice: Invoice) =>
    t.sourceMeta(format.day(invoice.invoice_date), format.day(invoice.due_date));

  return (
    <form noValidate onSubmit={onSubmit}>
      <DocumentPage
        icon={BanknotesIcon}
        kind={ap ? td.kind : td.kindAr}
        title={title}
        pills={ap ? <Badge dot>{t.status.draft}</Badge> : undefined}
        action={
          draft ? (
            <Button type="submit" loading={pending === "save"} disabled={pending !== null}>
              <CheckIcon aria-hidden="true" className="size-4" />
              {tc.save}
            </Button>
          ) : (
            <Button
              onClick={() => submit(true)}
              loading={pending === "post"}
              disabled={pending !== null}
            >
              <CheckIcon aria-hidden="true" className="size-4" />
              {t.postPayment}
            </Button>
          )
        }
        tools={
          <>
            {ap && !draft && (
              <Button
                type="submit"
                variant="secondary"
                loading={pending === "save"}
                disabled={pending !== null}
              >
                {t.saveDraft}
              </Button>
            )}
            <Button variant="ghost" onClick={() => navigate(back)} disabled={pending !== null}>
              {tc.cancel}
            </Button>
          </>
        }
        party={
          <div className="flex flex-col gap-3">
            {!fixed && (
              <RichPartyPicker
                ledger={ledger}
                value={partyId}
                onChange={(id) => {
                  setPartyId(id);
                  resetAllocations();
                  setPurchaseOrderId("");
                }}
                error={fieldErrors.party}
                autoFocus
              />
            )}
            {partyId &&
              (ap ? (
                <VendorLine id={partyId} currency={currency} />
              ) : (
                <CustomerLine id={partyId} currency={currency} />
              ))}
            {source && !draft && (
              <LockedSource
                label={documentLabel}
                number={source.number}
                meta={sourceMeta(source)}
                value={format.money(source.amount_due, source.currency)}
                hint={t.sourceHint}
              />
            )}
            {draft && rows.length > 0 && (
              <LockedSourceList
                label={ap ? t.editSourcesBill : t.editSourcesInvoice}
                hint={t.editSourcesHint}
                items={rows.map((row) => ({
                  id: row.id,
                  number: row.number,
                  meta: sourceMeta(row),
                  value: format.money(row.amount_due, row.currency),
                  taken:
                    rows.length > 1 && units(allocations[row.id]) > 0n
                      ? t.takes(money(units(allocations[row.id])))
                      : undefined,
                }))}
              />
            )}
          </div>
        }
        flow={
          draft ? (
            <DraftFlow draft={draft} />
          ) : !source ? undefined : ap ? (
            <FromBillFlow bill={source} />
          ) : (
            <FromInvoiceFlow invoice={source} />
          )
        }
        figures={
          <>
            <DocFigure
              label={texts.amountLabel}
              value={money(amount)}
              note={
                needsApproval ? (
                  <span title={messages.soon.approvalHint} className="inline-flex gap-1.5">
                    {messages.soon.approvalNote(format.money(APPROVAL_LIMIT, currency))}
                    <SoonBadge />
                  </span>
                ) : byCard ? (
                  t.creditCard
                ) : (
                  t.methods[method]
                )
              }
            />
            <DocFigure
              label={td.allocated}
              value={money(allocated)}
              note={(ap ? td.billCount : td.invoiceCount)(applied.length)}
            />
            <DocFigure
              label={t.unallocated}
              value={money(unallocated)}
              tone={unallocated < 0n ? "danger" : undefined}
              note={t.unallocatedNote}
            />
            <DocFigure
              label={td.openAfter}
              value={money(openTotal > allocated ? openTotal - allocated : 0n)}
              note={party?.name ?? (partyId ? undefined : texts.pickParty)}
            />
          </>
        }
        main={
          <>
            {formError && <Alert>{formError}</Alert>}
            <DocCard
              title={texts.applyTitle}
              subtitle={
                rows.length > 0 ? (ap ? td.billCount : td.invoiceCount)(rows.length) : undefined
              }
              actions={
                rows.length > 0 ? (
                  <Button variant="secondary" size="sm" onClick={allocate} disabled={amount <= 0n}>
                    {td.allocateOldest}
                  </Button>
                ) : undefined
              }
              bodyClassName={TABLE_BODY}
            >
              {!partyId ? (
                note(texts.pickParty)
              ) : !currency ? (
                note(td.pickCurrency)
              ) : invoices.error ? (
                <QueryError error={invoices.error} onRetry={invoices.refetch} />
              ) : invoices.isPending ? (
                <div
                  aria-busy="true"
                  className="mx-5 mb-5 h-24 animate-pulse rounded-lg bg-zinc-100 dark:bg-white/5"
                />
              ) : rows.length === 0 ? (
                note(draft ? t.nothingApplied : texts.noOpen(currency))
              ) : (
                <EditableTable
                  columns={columns}
                  rows={rows}
                  rowKey={(row) => row.id}
                  minWidth="48rem"
                  error={allocated > amount && amount > 0n ? t.overApplied : undefined}
                  footer={
                    <TableTotals
                      rows={[
                        { label: texts.amountLabel, value: money(amount) },
                        { label: td.allocated, value: money(allocated) },
                        { label: t.unallocated, value: money(unallocated), strong: true },
                      ]}
                    />
                  }
                />
              )}
              {ap && (
                <p className="border-t border-zinc-200 px-5 py-3 text-xs text-zinc-500 dark:border-white/10 dark:text-zinc-400">
                  {t.downPaymentNote}
                </p>
              )}
            </DocCard>
            <SoonCard title={messages.soon.files} note={messages.soon.filesNote} />
          </>
        }
        aside={
          <DocAside title={td.details}>
            <DocAsideSection title={td.payment}>
              <div className="flex flex-col gap-3">
                <MoneyField
                  label={texts.amountLabel}
                  hint={t.amountHint}
                  currency={currency}
                  decimals={decimals}
                  value={amountText}
                  onChange={(value) => setAmountOverride(value)}
                  error={fieldErrors.amount}
                />
                <TextField
                  label={t.paymentDate}
                  type="date"
                  value={paymentDate}
                  onChange={(event) => setPaymentDate(event.target.value)}
                  error={fieldErrors.date}
                />
                <SelectField
                  label={td.currency}
                  value={currency || undefined}
                  onChange={(code: string) => {
                    setCurrencyChoice(code);
                    resetAllocations();
                  }}
                  options={currencyOptions}
                  error={fieldErrors.currency}
                  disabled={fixed}
                />
                {ap && (
                  <SegmentedControl
                    size="sm"
                    label={t.paidWith}
                    value={payFrom}
                    onChange={setPayFrom}
                    options={[
                      { value: "account", label: t.paidWithAccount },
                      { value: "card", label: t.paidWithCard },
                    ]}
                  />
                )}
                {!byCard && (
                  <SelectField
                    label={t.method}
                    value={method}
                    onChange={changeMethod}
                    options={methods.map((value) => ({ value, label: t.methods[value] }))}
                  />
                )}
                {byCard ? (
                  <ComboboxField
                    label={t.creditCard}
                    hint={t.creditCardHint}
                    value={creditCardId}
                    onChange={setCreditCardId}
                    options={cardOptions}
                    loading={cards.isPending}
                    emptyText={t.noCards}
                    error={fieldErrors.card}
                  />
                ) : (
                  <ComboboxField
                    label={texts.depositAccount}
                    hint={t.depositHint}
                    value={cashAccountId}
                    onChange={setCashAccountId}
                    options={accountOptions}
                    loading={cashAccounts.isPending}
                    emptyText={t.noAccounts}
                    error={fieldErrors.account}
                  />
                )}
                <TextField
                  label={t.referenceLabel}
                  placeholder={t.referencePlaceholder}
                  value={reference}
                  onChange={(event) => setReference(event.target.value)}
                />
                {ap && partyId && allocated === 0n && (
                  <ComboboxField
                    label={t.purchaseOrder}
                    hint={t.purchaseOrderHint}
                    value={purchaseOrderId}
                    onChange={setPurchaseOrderId}
                    options={orderOptions}
                    loading={orders.isPending}
                    emptyText={t.noPurchaseOrders}
                  />
                )}
              </div>
            </DocAsideSection>
            {payee && (
              <DocAsideSection title={td.vendorAccount}>
                <FactRows
                  rows={[
                    [
                      payee.bank_name,
                      <span key="number" className="font-mono">
                        {payee.account_number}
                      </span>,
                    ],
                    [td.accountHolder, payee.account_holder],
                  ]}
                />
              </DocAsideSection>
            )}
          </DocAside>
        }
      />
    </form>
  );
}
