import { DetailSection, PageContainer, QueryError } from "@zerpto/ui";
import type { ApiError } from "../api/result";
import type { Ledger } from "../api/types";
import { useApPayment, useArPayment } from "../api/use-lookups";
import { ApPaymentView } from "../components/ap-payment-view";
import { ArPaymentView } from "../components/ar-payment-view";
import { useHost } from "../host";
import { paymentAccess } from "../permissions";

/**
 * `/payment/{ar|ap}/{id}`: one payment with the documents it was applied to. Both are shown as a
 * document (`ArPaymentView`, `ApPaymentView`), which brings its own page container.
 */
export function PaymentDetailPage({ ledger, id }: { ledger: Ledger; id: string }) {
  const { permissions } = useHost();
  if (!paymentAccess(permissions, ledger).read) {
    return (
      <PageContainer>
        <QueryError error={{ status: 403 }} onRetry={() => {}} />
      </PageContainer>
    );
  }
  return ledger === "ar" ? <ArDetail id={id} /> : <ApDetail id={id} />;
}

function Loading() {
  return (
    <div aria-busy="true" className="h-80 animate-pulse rounded-2xl bg-zinc-100 dark:bg-white/5" />
  );
}

function Failed({ error, onRetry }: { error: ApiError; onRetry: () => void }) {
  return (
    <DetailSection>
      <QueryError error={error} onRetry={onRetry} />
    </DetailSection>
  );
}

function ArDetail({ id }: { id: string }) {
  const query = useArPayment(id);
  if (query.data) return <ArPaymentView payment={query.data} />;
  return (
    <PageContainer>
      {query.error ? <Failed error={query.error} onRetry={query.refetch} /> : <Loading />}
    </PageContainer>
  );
}

function ApDetail({ id }: { id: string }) {
  const query = useApPayment(id);
  if (query.data) return <ApPaymentView payment={query.data} refetch={query.refetch} />;
  return (
    <PageContainer>
      {query.error ? <Failed error={query.error} onRetry={query.refetch} /> : <Loading />}
    </PageContainer>
  );
}
