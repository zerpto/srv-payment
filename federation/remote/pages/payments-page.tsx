import { EyeIcon, PencilSquareIcon } from "@heroicons/react/16/solid";
import { BanknotesIcon, PlusIcon } from "@heroicons/react/24/outline";
import {
  Alert,
  type Column,
  DataTable,
  EmptyState,
  PageContainer,
  PageHeader,
  QueryError,
  RowMenu,
  Section,
  SegmentedControl,
  type SortItem,
  SwitchField,
  TextLink,
} from "@zerpto/ui";
import { useState } from "react";
import type { CashAccount, CreditCard, Ledger, Payment } from "../api/types";
import { useCashAccounts, useCreditCards, useInvoice } from "../api/use-lookups";
import { STATUS_FILTERS, usePaymentList, useStatusCounts } from "../api/use-payment-list";
import { PartyField } from "../components/party-field";
import { PartyName } from "../components/party-name";
import { PaymentStatusBadge } from "../components/status-badge";
import { useHost } from "../host";
import { takeFlash } from "../lib/flash";
import { sum, units } from "../lib/money";
import { useFormat } from "../lib/use-format";
import { useUrlFlag, useUrlParam, useUrlText } from "../lib/use-url-param";
import { paymentAccess } from "../permissions";
import { paths } from "../router";

/** `/payment/ar` or `/payment/ap`: the payments, newest first, with filters and paging. */
export function PaymentsPage({ ledger }: { ledger: Ledger }) {
  const { permissions } = useHost();
  if (!paymentAccess(permissions, ledger).read) {
    return (
      <PageContainer>
        <QueryError error={{ status: 403 }} onRetry={() => {}} />
      </PageContainer>
    );
  }
  return <PaymentList ledger={ledger} />;
}

function partyOf(payment: Payment) {
  return "customer_id" in payment ? payment.customer_id : payment.vendor_id;
}

/** The numbers of the invoices or bills a payment was applied to: two, then how many more. */
function Documents({ ledger, payment }: { ledger: Ledger; payment: Payment }) {
  const ids = payment.allocations.map((allocation) => allocation.invoice_id);
  if (ids.length === 0) return <>—</>;
  return (
    <span className="flex gap-2 font-mono">
      {ids.slice(0, 2).map((id) => (
        <DocumentNumber key={id} ledger={ledger} id={id} />
      ))}
      {ids.length > 2 && <span className="text-zinc-400">+{ids.length - 2}</span>}
    </span>
  );
}

/** One invoice's or bill's number, from invoicing; the start of its id when it cannot be read. */
function DocumentNumber({ ledger, id }: { ledger: Ledger; id: string }) {
  const invoice = useInvoice(ledger, id);
  if (invoice.data) return <span>{invoice.data.number}</span>;
  return <span title={id}>{invoice.isPending ? "…" : id.slice(0, 12)}</span>;
}

/** Where a payment's money came from or went into, by name. */
function accountName(
  payment: Payment,
  accounts: CashAccount[] | undefined,
  cards: CreditCard[] | undefined,
) {
  const cashAccountId =
    "paid_via" in payment ? payment.paid_via.cash_account_id : payment.cash_account_id;
  const cardId = "paid_via" in payment ? payment.paid_via.credit_card_id : null;
  const found = cardId
    ? cards?.find((card) => card.id === cardId)
    : accounts?.find((account) => account.id === cashAccountId);
  return found ? [found.bank_name, found.name].filter(Boolean).join(" · ") : "—";
}

function PaymentList({ ledger }: { ledger: Ledger }) {
  const { t: messages, permissions, navigate } = useHost();
  const t = messages.payments;
  const texts = messages.ledgers[ledger];
  const tc = messages.common;
  const format = useFormat();
  const { manage } = paymentAccess(permissions, ledger);
  const [party, setParty] = useUrlText(ledger === "ar" ? "customer_id" : "vendor_id");
  const [unallocatedOnly, setUnallocatedOnly] = useUrlFlag("unallocated");
  const [status, setStatus] = useUrlParam("status", "all", STATUS_FILTERS);
  const [sort, setSort] = useState<SortItem[]>([]);
  // The notice left by the page that sent the user here (on a host without toasts).
  const [notice, setNotice] = useState<string | null>(takeFlash);
  const ap = ledger === "ap";
  // The API sorts by one field: the last one clicked.
  const sorted = sort.at(-1);
  const [query, setQuery] = useState("");
  const list = usePaymentList(ledger, {
    partyId: party || undefined,
    hasUnallocated: ap && unallocatedOnly,
    status: ap && status !== "all" ? status : undefined,
    sort: sorted ? (sorted.direction === "asc" ? "payment_date" : "-payment_date") : undefined,
  });
  const accounts = useCashAccounts().data;
  const wanted = query.trim().toLocaleLowerCase();
  // The API has no text search: this looks through the pages loaded so far.
  const shown = wanted
    ? list.rows.filter((payment) =>
        [
          payment.id,
          payment.reference,
          payment.payment_date,
          payment.amount,
          payment.method ? t.methods[payment.method] : undefined,
          ...payment.allocations.map((row) => row.invoice_id),
        ].some((text) => text?.toLocaleLowerCase().includes(wanted)),
      )
    : list.rows;
  const cards = useCreditCards(ap).data;

  const money = (payment: Payment, amount: string | bigint) =>
    format.money(amount, payment.currency);
  // A customer payment is posted when it is recorded.
  const statusBadge = (payment: Payment) => (
    <PaymentStatusBadge status={"status" in payment ? payment.status : "posted"} />
  );

  const columns: Column<Payment>[] = [
    {
      id: "date",
      header: t.paymentDate,
      frozen: true,
      sortable: true,
      cell: (payment) => (
        <>
          <TextLink href={paths.payment(ledger, payment.id)} className="font-medium">
            {format.day(payment.payment_date)}
          </TextLink>
          <span className="mt-1 flex flex-col items-start gap-1 text-zinc-500 lg:hidden dark:text-zinc-400">
            <span>
              <PartyName ledger={ledger} id={partyOf(payment)} />
            </span>
            {statusBadge(payment)}
          </span>
        </>
      ),
    },
    {
      id: "party",
      header: texts.party,
      hideBelow: "lg",
      cell: (payment) => (
        <span className="block max-w-56 truncate">
          <PartyName ledger={ledger} id={partyOf(payment)} />
        </span>
      ),
    },
    {
      id: "method",
      header: t.method,
      hideBelow: "xl",
      cell: (payment) =>
        payment.method
          ? t.methods[payment.method]
          : "paid_via" in payment && payment.paid_via.credit_card_id
            ? t.creditCard
            : "—",
    },
    {
      id: "account",
      header: texts.depositAccount,
      hideBelow: "xl",
      cell: (payment) => accountName(payment, accounts, cards),
    },
    {
      id: "documents",
      header: texts.documents,
      hideBelow: "md",
      cell: (payment) => <Documents ledger={ledger} payment={payment} />,
    },
    {
      id: "reference",
      header: t.reference,
      hideBelow: "xl",
      cell: (payment) => <span className="font-mono">{payment.reference ?? "—"}</span>,
    },
    {
      id: "amount",
      header: t.amount,
      align: "right",
      cell: (payment) => (
        <span className="font-medium text-zinc-900 dark:text-white">
          {money(payment, payment.amount)}
        </span>
      ),
    },
    {
      id: "unallocated",
      header: t.unallocated,
      align: "right",
      hideBelow: "xl",
      cell: (payment) => {
        const left =
          "unallocated_amount" in payment
            ? units(payment.unallocated_amount)
            : units(payment.amount) - sum(payment.allocations.map((row) => row.amount));
        return left > 0n ? money(payment, left) : "—";
      },
    },
    {
      id: "status",
      header: tc.status,
      hideBelow: "lg",
      cell: statusBadge,
    },
    {
      id: "menu",
      header: t.actions,
      srOnly: true,
      narrow: true,
      cell: (payment) => (
        <RowMenu
          label={t.actions}
          items={[
            {
              label: t.view,
              icon: EyeIcon,
              onClick: () => navigate(paths.payment(ledger, payment.id)),
            },
            {
              label: tc.edit,
              icon: PencilSquareIcon,
              onClick: () => navigate(paths.edit(ledger, payment.id)),
              hidden: !manage || !("status" in payment) || payment.status !== "draft",
            },
          ]}
        />
      ),
    },
  ];

  const createButton = manage ? (
    <TextLink href={paths.create(ledger)} variant="primary">
      <PlusIcon aria-hidden="true" className="size-4" />
      {t.create}
    </TextLink>
  ) : undefined;

  return (
    <PageContainer>
      <PageHeader title={texts.title} description={texts.description} actions={createButton} />
      {notice && (
        <Alert tone="info" className="mb-3">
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
      <Section.Wrapper>
        <Section>
          <DataTable
            list={{ ...list, rows: shown }}
            isSearchable
            searchValue={query}
            onSearchChange={setQuery}
            searchPlaceholder={t.searchRows}
            searchLabel={t.searchRows}
            columns={columns}
            rowKey={(payment) => payment.id}
            filtered={
              wanted !== "" || Boolean(party) || (ap && (unallocatedOnly || status !== "all"))
            }
            sort={sort}
            onSortChange={setSort}
            filters={
              <>
                {ap && (
                  <StatusFilter
                    value={status}
                    onChange={setStatus}
                    partyId={party || undefined}
                    hasUnallocated={unallocatedOnly}
                  />
                )}
                <div className="w-full sm:w-64">
                  <PartyField
                    ledger={ledger}
                    value={party}
                    onChange={setParty}
                    label={texts.party}
                    anyLabel={texts.anyParty}
                    compact
                  />
                </div>
                {ap && (
                  <SwitchField
                    label={t.onlyUnallocated}
                    checked={unallocatedOnly}
                    onChange={setUnallocatedOnly}
                  />
                )}
              </>
            }
            empty={
              <EmptyState
                icon={BanknotesIcon}
                title={texts.empty}
                description={texts.emptyBody}
                action={createButton}
              />
            }
          />
        </Section>
      </Section.Wrapper>
    </PageContainer>
  );
}

/** The vendor payment statuses, each with how many it holds. */
function StatusFilter({
  value,
  onChange,
  partyId,
  hasUnallocated,
}: {
  value: (typeof STATUS_FILTERS)[number];
  onChange: (value: (typeof STATUS_FILTERS)[number]) => void;
  partyId: string | undefined;
  hasUnallocated: boolean;
}) {
  const { t } = useHost();
  const counts = useStatusCounts({ partyId, hasUnallocated });
  return (
    <SegmentedControl
      size="sm"
      label={t.common.status}
      value={value}
      onChange={onChange}
      options={STATUS_FILTERS.map((option) => {
        const label = option === "all" ? t.common.all : t.payments.status[option];
        const count = counts[option];
        return { value: option, label: count === undefined ? label : `${label} · ${count}` };
      })}
    />
  );
}
