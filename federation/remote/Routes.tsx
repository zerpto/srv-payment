import type { ExtensionRoutesProps } from "@zerpto/ui/extension";
import { PageContainer } from "@zerpto/ui";
import { HostProvider } from "./host";
import { messages } from "./messages";
import { NotFoundPage } from "./pages/not-found-page";
import type { PageProps } from "./pages/page-props";
import { PaymentDetailPage } from "./pages/payment-detail-page";
import { PaymentFormPage } from "./pages/payment-form-page";
import { PaymentsPage } from "./pages/payments-page";
import { matchRoute } from "./router";
import "./styles.css";

/**
 * The module the host loads (`./Routes`). It runs inside the host's `UiProvider` and extension
 * scope, so it adds neither.
 */
export default function Routes(props: ExtensionRoutesProps) {
  const route = matchRoute(props.path);
  const t = messages[props.locale];
  const page: PageProps = { ...props, t };
  return (
    <HostProvider value={{ ...props, t }}>
      {route.page === "list" && <PaymentsPage key={route.ledger} ledger={route.ledger} />}
      {route.page === "form" && (
        <PaymentFormPage
          key={`${route.ledger}/${route.id ?? "new"}${route.id ? "" : props.search}`}
          ledger={route.ledger}
          id={route.id}
          search={props.search}
        />
      )}
      {route.page === "detail" && (
        <PaymentDetailPage
          key={`${route.ledger}/${route.id}`}
          ledger={route.ledger}
          id={route.id}
        />
      )}
      {route.page === "not-found" && (
        <PageContainer>
          <NotFoundPage {...page} />
        </PageContainer>
      )}
    </HostProvider>
  );
}
