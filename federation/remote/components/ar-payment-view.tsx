import { BanknotesIcon, ListBulletIcon } from "@heroicons/react/24/outline";
import {
  Alert,
  Badge,
  type Column,
  DataTable,
  DocAside,
  DocAsideSection,
  DocCard,
  DocFigure,
  DocFooter,
  DocumentPage,
  EmptyState,
  FactRows,
  lineTable,
} from "@zerpto/ui";
import { useState } from "react";
import type { Allocation, ArPayment, Invoice, InvoiceStatus } from "../api/types";
import { type ArChain, useArChain } from "../api/use-ar-chain";
import { useCashAccounts, useParty } from "../api/use-lookups";
import { useHost } from "../host";
import { takeFlash } from "../lib/flash";
import { sum, units } from "../lib/money";
import { useBreadcrumbs } from "../lib/use-breadcrumbs";
import { useFormat } from "../lib/use-format";
import { paths } from "../router";
import { staticList, TABLE_BODY } from "./data-card";
import { JournalNumber } from "./journal-number";
import { ArPaymentFlow } from "./payment-flow";
import { SoonCard } from "./soon";
import { CustomerLine } from "./vendor-line";

/**
 * A customer payment as a document: header with the customer, flow and figures; the invoices it
 * is allocated to; the facts beside them. Read only: it is posted when recorded and never changes.
 */
export function ArPaymentView({ payment }: { payment: ArPayment }) {
  const { t: messages } = useHost();
  const t = messages.payments;
  const td = messages.doc;
  const tc = messages.common;
  const format = useFormat();
  const [notice, setNotice] = useState<string | null>(takeFlash);

  const chain = useArChain(payment.allocations.map((allocation) => allocation.invoice_id));
  const customer = useParty("ar", payment.customer_id).data;
  const cashAccounts = useCashAccounts();
  const account = cashAccounts.data?.find((row) => row.id === payment.cash_account_id);

  const money = (value: string | bigint) => format.money(value, payment.currency);
  const title = t.detailTitle(money(payment.amount));
  const method = payment.method ? t.methods[payment.method] : undefined;
  const invoices = payment.allocations.flatMap((allocation) => {
    const invoice = chain?.invoices.get(allocation.invoice_id);
    return invoice ? [invoice] : [];
  });
  /** Every allocated invoice was read, so figures summed over them are complete. */
  const allRead = chain !== undefined && invoices.length === payment.allocations.length;
  const stillOpen = sum(invoices.map((invoice) => invoice.amount_due));
  const unapplied = units(payment.amount) - sum(payment.allocations.map((row) => row.amount));

  useBreadcrumbs([
    { label: messages.title },
    { label: messages.ledgers.ar.title, href: paths.list("ar") },
    { label: payment.reference ?? format.day(payment.payment_date) },
  ]);

  const days = customer?.payment_terms_days;
  const related: [string, React.ReactNode][] = [
    [td.stages.salesOrder, chain?.orders],
    [td.stages.delivery, chain?.deliveries],
    [td.stages.invoice, invoices],
  ].flatMap(([label, rows]) => {
    const documents = (rows ?? []) as { id: string; number: string }[];
    if (documents.length === 0) return [];
    const numbers = (
      <span className="flex flex-col items-end font-mono">
        {documents.map((document) => (
          <span key={document.id}>{document.number}</span>
        ))}
      </span>
    );
    return [[label as string, numbers]];
  });

  return (
    <DocumentPage
      icon={BanknotesIcon}
      kind={td.kindAr}
      title={title}
      pills={
        <Badge tone="success" dot>
          {t.status.posted}
        </Badge>
      }
      onPrint={() => window.print()}
      party={<CustomerLine id={payment.customer_id} currency={payment.currency} />}
      flow={
        <ArPaymentFlow
          chain={chain}
          payment={{
            id: payment.id,
            label: payment.reference ?? t.status.posted,
            posted: true,
          }}
        />
      }
      figures={
        <>
          <DocFigure label={td.received} value={money(payment.amount)} note={method} />
          <DocFigure
            label={td.invoicesPaid}
            value={td.invoiceCount(payment.allocations.length)}
            note={unapplied > 0n ? t.unapplied(money(unapplied)) : td.fullyApplied}
          />
          {allRead && payment.allocations.length > 0 && (
            <DocFigure
              label={td.stillOpen}
              value={money(stillOpen)}
              note={stillOpen === 0n ? td.allSettled : td.notPaidYet}
            />
          )}
          <DocFigure
            label={td.receivedOn}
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
          <InvoicesCard payment={payment} chain={chain} />
          <SoonCard title={messages.soon.files} note={messages.soon.filesNote} />
        </>
      }
      after={<SoonCard title={messages.soon.activity} note={messages.soon.activityNote} />}
      aside={
        <DocAside title={td.about}>
          <DocAsideSection title={td.dates}>
            <FactRows
              rows={[
                [t.paymentDate, format.day(payment.payment_date)],
                [td.recordedAt, format.dateTime(payment.created_at)],
              ]}
            />
          </DocAsideSection>
          <DocAsideSection title={td.commercial}>
            <FactRows
              rows={[
                ...(typeof days === "number"
                  ? [[td.paymentTerms, td.days(days)] as [string, string]]
                  : []),
                [td.currency, payment.currency],
              ]}
            />
          </DocAsideSection>
          <DocAsideSection title={td.money}>
            <FactRows
              rows={[
                [t.method, method ?? "—"],
                [
                  messages.ledgers.ar.depositAccount,
                  account
                    ? [account.name, account.account_number].filter(Boolean).join(" · ")
                    : "—",
                ],
                [
                  t.reference,
                  <span key="reference" className="font-mono">
                    {payment.reference ?? "—"}
                  </span>,
                ],
              ]}
            />
          </DocAsideSection>
          {payment.journal_entry_id && (
            <DocAsideSection title={t.journalEntry}>
              <JournalNumber id={payment.journal_entry_id} />
            </DocAsideSection>
          )}
          {related.length > 0 && (
            <DocAsideSection title={td.related}>
              <FactRows rows={related} />
            </DocAsideSection>
          )}
        </DocAside>
      }
    />
  );
}

const invoiceTones: Record<InvoiceStatus, "neutral" | "brand" | "success"> = {
  draft: "neutral",
  posted: "neutral",
  partially_paid: "brand",
  paid: "success",
  void: "neutral",
};

type Row = {
  allocation: Allocation;
  /** Absent while it is read, or when it cannot be: the row then shows the invoice's id. */
  invoice: Invoice | undefined;
  number: string;
};

/** What a customer payment settled, invoice by invoice, with the totals under them. */
function InvoicesCard({ payment, chain }: { payment: ArPayment; chain: ArChain | undefined }) {
  const { t: messages } = useHost();
  const t = messages.payments;
  const td = messages.doc;
  const format = useFormat();

  const money = (value: string | bigint) => format.money(value, payment.currency);
  const applied = sum(payment.allocations.map((row) => row.amount));
  const unapplied = units(payment.amount) - applied;
  const rows: Row[] = payment.allocations.map((allocation) => {
    const invoice = chain?.invoices.get(allocation.invoice_id);
    return {
      allocation,
      invoice,
      number: invoice?.number ?? (chain ? allocation.invoice_id : "…"),
    };
  });

  const columns: Column<Row>[] = [
    {
      id: "invoice",
      header: td.invoice,
      frozen: true,
      cell: (row) => (
        <span className="font-mono font-semibold text-zinc-900 dark:text-white">{row.number}</span>
      ),
    },
    {
      id: "date",
      header: t.date,
      hideBelow: "lg",
      cell: (row) => (row.invoice ? format.day(row.invoice.invoice_date) : "—"),
    },
    {
      id: "due",
      header: t.due,
      hideBelow: "lg",
      cell: (row) => (row.invoice ? format.day(row.invoice.due_date) : "—"),
    },
    {
      id: "status",
      header: messages.common.status,
      hideBelow: "sm",
      cell: (row) =>
        row.invoice ? (
          <Badge tone={invoiceTones[row.invoice.status]} dot>
            {td.invoiceStatus[row.invoice.status]}
          </Badge>
        ) : (
          "—"
        ),
    },
    {
      id: "total",
      header: td.invoiceTotal,
      align: "right",
      hideBelow: "md",
      cell: (row) => (row.invoice ? format.money(row.invoice.total, row.invoice.currency) : "—"),
    },
    {
      id: "open",
      header: td.stillOpen,
      align: "right",
      hideBelow: "md",
      cell: (row) =>
        row.invoice ? format.money(row.invoice.amount_due, row.invoice.currency) : "—",
    },
    {
      id: "allocated",
      header: td.allocated,
      align: "right",
      cell: (row) => <span className={lineTable.chip}>{money(row.allocation.amount)}</span>,
    },
  ];

  return (
    <DocCard title={t.appliedTo} subtitle={td.invoiceCount(rows.length)} bodyClassName={TABLE_BODY}>
      {rows.length === 0 ? (
        <p className="px-5 pb-4 text-sm text-zinc-500 dark:text-zinc-400">{t.nothingApplied}</p>
      ) : (
        <DataTable
          list={staticList(rows)}
          columns={columns}
          rowKey={(row) => row.allocation.invoice_id}
          empty={<EmptyState icon={ListBulletIcon} title={t.nothingApplied} />}
        />
      )}
      <DocFooter
        notesTitle={unapplied > 0n ? td.note : ""}
        notes={unapplied > 0n ? [t.unappliedNote] : []}
        totals={[
          { label: td.applied, value: money(applied) },
          ...(unapplied > 0n ? [{ label: td.unappliedTotal, value: money(unapplied) }] : []),
          { label: td.received, value: money(payment.amount), emphasis: "grand" },
        ]}
      />
    </DocCard>
  );
}
