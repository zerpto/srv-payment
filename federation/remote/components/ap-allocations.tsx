import { XMarkIcon } from "@heroicons/react/20/solid";
import { ListBulletIcon } from "@heroicons/react/24/outline";
import {
  Alert,
  Button,
  type Column,
  ConfirmDialog,
  DataTable,
  DocCard,
  DocFooter,
  EmptyState,
  lineTable,
} from "@zerpto/ui";
import { useState } from "react";
import type { Allocation, ApPayment, Invoice } from "../api/types";
import { useClient } from "../api/use-client";
import { useErrorMessage } from "../api/use-error-message";
import type { PaymentChain } from "../api/use-payment-chain";
import { useHost } from "../host";
import { units } from "../lib/money";
import { announce } from "../lib/notify";
import { useFormat } from "../lib/use-format";
import { staticList, TABLE_BODY } from "./data-card";

type Row = {
  no: number;
  allocation: Allocation;
  /** Absent while it is read, or when it cannot be: the row then shows the bill's id. */
  bill: Invoice | undefined;
  number: string;
  orders: string[];
};

/** The bills a vendor payment is allocated to, then what was applied and what is left. */
export function ApAllocations({
  payment,
  chain,
  removable,
  onRemoved,
}: {
  payment: ApPayment;
  /** `undefined` while it is read. */
  chain: PaymentChain | undefined;
  removable: boolean;
  onRemoved: () => void;
}) {
  const host = useHost();
  const t = host.t.payments;
  const td = host.t.doc;
  const client = useClient();
  const errorMessage = useErrorMessage();
  const format = useFormat();
  const [query, setQuery] = useState("");
  const [removing, setRemoving] = useState<Row | null>(null);
  const [error, setError] = useState<string | null>(null);

  const money = (value: string | bigint) => format.money(value, payment.currency);
  const applied = payment.allocations.reduce((total, row) => total + units(row.amount), 0n);
  const unapplied = units(payment.unallocated_amount);

  const rows: Row[] = payment.allocations.map((allocation, index) => {
    const bill = chain?.bills.get(allocation.invoice_id);
    const orderIds = (chain?.receipts ?? [])
      .filter((receipt) => bill?.receipt_ids?.includes(receipt.id))
      .flatMap((receipt) => receipt.purchase_order_ids);
    return {
      no: index + 1,
      allocation,
      bill,
      number: bill?.number ?? (chain ? allocation.invoice_id : "…"),
      orders: (chain?.orders ?? [])
        .filter((order) => orderIds.includes(order.id))
        .map((order) => order.number),
    };
  });
  const wanted = query.trim().toLocaleLowerCase();
  const shown = rows.filter(
    (row) =>
      !wanted ||
      [row.number, row.bill?.vendor_invoice_number, ...row.orders].some((text) =>
        text?.toLocaleLowerCase().includes(wanted),
      ),
  );
  // A column with nothing to show in any row is left out.
  const hasBills = rows.some((row) => row.bill);

  const columns: Column<Row>[] = [
    {
      id: "bill",
      header: td.bill,
      frozen: true,
      cell: (row) => (
        <span className="flex min-w-0 items-baseline gap-2">
          <span className="w-6 shrink-0 text-zinc-400 tabular-nums">{row.no}</span>
          <span className="font-mono font-semibold text-zinc-900 dark:text-white">
            {row.number}
          </span>
        </span>
      ),
    },
    ...(rows.some((row) => row.bill?.vendor_invoice_number)
      ? [
          {
            id: "vendorInvoice",
            header: td.vendorInvoice,
            hideBelow: "xl",
            cell: (row) => (
              <span className="font-mono text-[11px] text-zinc-500 dark:text-zinc-400">
                {row.bill?.vendor_invoice_number ?? "—"}
              </span>
            ),
          } satisfies Column<Row>,
        ]
      : []),
    ...(rows.some((row) => row.orders.length > 0)
      ? [
          {
            id: "orders",
            header: td.orders,
            hideBelow: "lg",
            cell: (row) => <span className="font-mono">{row.orders.join(", ") || "—"}</span>,
          } satisfies Column<Row>,
        ]
      : []),
    ...(hasBills
      ? [
          {
            id: "due",
            header: t.due,
            hideBelow: "lg",
            cell: (row) => (row.bill ? format.day(row.bill.due_date) : "—"),
          } satisfies Column<Row>,
          {
            id: "total",
            header: td.billTotal,
            align: "right",
            hideBelow: "md",
            cell: (row) => (row.bill ? format.money(row.bill.total, row.bill.currency) : "—"),
          } satisfies Column<Row>,
        ]
      : []),
    {
      id: "now",
      header: td.thisPayment,
      align: "right",
      cell: (row) => <span className={lineTable.chip}>{money(row.allocation.amount)}</span>,
    },
    ...(hasBills
      ? [
          {
            id: "stillDue",
            header: td.stillDue,
            align: "right",
            cell: (row) =>
              !row.bill ? (
                "—"
              ) : units(row.bill.amount_due) === 0n ? (
                <span className="text-accent-700 dark:text-accent-400">{td.settled}</span>
              ) : (
                <span className="font-medium text-zinc-900 dark:text-white">
                  {format.money(row.bill.amount_due, row.bill.currency)}
                </span>
              ),
          } satisfies Column<Row>,
        ]
      : []),
    ...(removable
      ? [
          {
            id: "remove",
            header: td.actions,
            srOnly: true,
            align: "right",
            narrow: true,
            cell: (row) => (
              <Button
                size="sm"
                variant="ghost"
                onClick={() => setRemoving(row)}
                aria-label={`${t.removeAllocation} ${row.number}`}
              >
                <XMarkIcon aria-hidden="true" className="size-4" />
                {t.removeAllocation}
              </Button>
            ),
          } satisfies Column<Row>,
        ]
      : []),
  ];

  return (
    <DocCard title={t.appliedTo} subtitle={td.billCount(rows.length)} bodyClassName={TABLE_BODY}>
      {error && <Alert className="mx-5 mb-3">{error}</Alert>}
      {rows.length === 0 ? (
        <p className="px-5 pb-4 text-sm text-zinc-500 dark:text-zinc-400">{t.nothingApplied}</p>
      ) : (
        <DataTable
          list={staticList(shown)}
          columns={columns}
          rowKey={(row) => row.allocation.invoice_id}
          empty={<EmptyState icon={ListBulletIcon} title={t.nothingApplied} />}
          filtered={wanted !== ""}
          isSearchable
          searchValue={query}
          onSearchChange={setQuery}
          searchPlaceholder={td.search}
          searchLabel={td.search}
        />
      )}

      <DocFooter
        notesTitle={unapplied > 0n ? td.note : ""}
        notes={unapplied > 0n ? [t.unappliedNote] : []}
        totals={[
          { label: td.applied, value: money(applied) },
          ...(unapplied > 0n ? [{ label: td.unappliedTotal, value: money(unapplied) }] : []),
          {
            label: payment.status === "posted" ? td.amountPaid : t.amount,
            value: money(payment.amount),
            emphasis: "grand",
          },
        ]}
      />

      <ConfirmDialog
        open={removing !== null}
        onClose={() => setRemoving(null)}
        title={t.removeAllocationTitle}
        description={
          removing ? t.removeAllocationBody(money(removing.allocation.amount), removing.number) : ""
        }
        confirmLabel={t.removeAllocationSubmit}
        onConfirm={async () => {
          if (!removing) return true;
          setError(null);
          const result = await client.removeAllocation(payment.id, removing.allocation.invoice_id);
          if (!result.ok) {
            setError(errorMessage(result));
            return true;
          }
          announce(host, t.allocationRemoved);
          onRemoved();
          return true;
        }}
      />
    </DocCard>
  );
}
