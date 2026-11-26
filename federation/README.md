# Payments frontend

The pluggable frontend of the payment service: a first-party extension for the web app
(`web.app`) to load at run time. The theme and components come from [`@zerpto/ui`](../../web.ui).
The backend is in [`../service`](../service).

It has the payment screens, in English and Bahasa Indonesia, ported from `web.app`'s finance
screens (`components/finance/payments-page.tsx`, `payment-detail.tsx`, `payment-form.tsx`,
`apply-payment-dialog.tsx`):

| Path                      | Page                                                                                  | Permission  |
| ------------------------- | ------------------------------------------------------------------------------------- | ----------- |
| `/payment`, `/payment/ar` | Customer payments: list, customer filter, load more                                   | `ar.read`   |
| `/payment/ar/new`         | Record a customer payment and apply it to open invoices (`?invoice=` starts from one) | `ar.manage` |
| `/payment/ar/{id}`        | One customer payment with its allocations                                             | `ar.read`   |
| `/payment/ap`             | Vendor payments: list, vendor filter, only-unallocated                                | `ap.read`   |
| `/payment/ap/new`         | Record a vendor payment (draft): bills, down payment, card (`?bill=` starts from one) | `ap.manage` |
| `/payment/ap/{id}`        | One vendor payment as a document (see below)                                          | `ap.read`   |
| `/payment/ap/{id}/edit`   | Change a draft vendor payment (same layout as new)                                    | `ap.manage` |
| `/payment/ar/{id}/edit`   | Explains that a customer payment is posted and can't change                           | `ar.manage` |

Detail and form pages of both sides are documents of the `@zerpto/ui` kit (`DocumentPage`,
`FlowBar`, `DocCard`, with `EditableTable` on the forms): header with the customer or vendor, the
chain (order, delivery or receipt, invoice or bill, payment), the figures, what the payment is
applied to and the facts beside them. A vendor payment is confirmed, cancelled, voided, applied and
unapplied from its page, and its form saves a draft or saves and confirms it. A customer payment is
posted when it is recorded and has no edit page. What other services hold is read when the page
opens; what cannot be read (no access, or not served) is left out.

The flow bar shows the steps before a payment on the view pages, on a draft and on a new payment
started from an invoice or bill. The customer chain's sources come from the invoice lines
(`sales_order_id`, `delivery_id`), the vendor chain's from the bill's receipts, their purchase orders
and a down payment's order. Several documents open a menu. Each step needs that extension's read
permission (`zerpto.invoicing.ar|ap`, `zerpto.order.sales|purchasing`,
`zerpto.fulfillment.sales|purchasing`); without it, or when a read fails, the step is dimmed and
nothing is asked. A step with no source (a hand-typed invoice, a down payment's bill) is empty.
Quotation is shown as "Soon".

The manifest declares `ar.read`, `ar.manage`, `ap.read` and `ap.manage` and two menu entries
(`/payment/ar`, `/payment/ap`). Pickers and names read other services' public APIs through the
host's `apiFetch` (partner, invoicing,
accounting, order, fulfillment, reference-data); they are listed in
`../service/README.md` under Service dependencies. Money is summed in `bigint` ten-thousandths
(`remote/lib/money.ts`), never in floats.

**`web.app` cannot load it yet.** See [How the web app finds it](#how-the-web-app-finds-it).

One **Next.js 16** app serves everything on **one port, 3012**:

| URL                                         | What                                                |
| ------------------------------------------- | --------------------------------------------------- |
| <http://localhost:3012/>                    | Index page listing these URLs                       |
| <http://localhost:4012/manifest.yaml>       | The extension's manifest                            |
| <http://localhost:3012/mf/mf-manifest.json> | Module Federation manifest, the manifest's `remote` |
| `http://localhost:3012/mf/static/...`       | Remote entry, chunks and stylesheets                |

Next.js cannot expose Module Federation modules itself, so the federated UI in `remote/` is built
by **Rsbuild** (Module Federation 2.0) into `public/mf/`, which Next.js serves as static files. That
output is generated and gitignored.

The contract between host and extension (props, shared libraries, CSS scoping) is defined in
`web.ui`: read [its README](../../web.ui/README.md) and `src/extension.ts`. It is not repeated here.

## Set up and run

Needs Node 22.12 or later and pnpm. For now `@zerpto/ui` is linked to the local checkout
(`link:../../web.ui` in `package.json`), because the document kit is not in a released tag yet, so
check `web.ui` out beside this repository. For a release, `package.json` must have the web-ui git dependency
instead (`git+https://github.com/zerpto/web-ui.git#semver:~0.1.1`); the root [README](../README.md#docker) says how
to switch and how the image gets it.

```bash
pnpm install
pnpm dev                      # for web.app, http://localhost:3012
pnpm dev:standalone           # alone, with a mock host, same address
pnpm build && pnpm start      # production
```

| Command                                       | What                                                               |
| --------------------------------------------- | ------------------------------------------------------------------ |
| `pnpm dev`                                    | Builds the remote, rebuilds it on change, and runs `next dev`      |
| `pnpm build`                                  | `public/mf/` (Rsbuild), then `next build`                          |
| `pnpm start`                                  | `next start` on what `pnpm build` made                             |
| `pnpm dev:standalone`                         | Rsbuild dev server with the mock host                              |
| `pnpm build:standalone`, `preview:standalone` | The mock host as a static site in `dist-standalone/`, and serve it |
| `pnpm typecheck`, `pnpm format:check`         | Checks                                                             |

- The remote is **always a production build**, so a `next dev` and a production web app can both
  load it. There is no hot reload inside the web app: after a change under `remote/`, reload the
  page. Use the standalone run for hot reload.
- The servers use the same port, so run one at a time. `pnpm dev` and `pnpm build` also write the
  same folders; run `pnpm build` again before `pnpm start`.
- Rsbuild prints a Module Federation warning that CORS options are not set. With `pnpm dev`, CORS
  is set in `proxy.ts`, not by an Rsbuild server.

### Standalone mock host

`remote/standalone/` stands in for the web app, with switches for language and dark mode. It passes
every permission of the manifest plus the read keys the flow bar needs from other extensions (whose
pages it does not have, so those links show "not found"), and `mock-api.ts` answers the payment endpoints from an
in-memory store (confirm and void only change the status) and the lookups with canned rows. It runs on
Rsbuild alone, without Next.js. It is never part of the build for the host, and `dist-standalone/`
must never be deployed for the web app.

## Settings

The port is `port` in [`extension.json`](extension.json). Override it with the `PORT` environment
variable (`PORT=3114 pnpm dev`), not in `.env`. The rest is in [`.env.example`](.env.example),
read when the server starts (no rebuild needed):

| Variable        | Default                   | What                                                                              |
| --------------- | ------------------------- | --------------------------------------------------------------------------------- |
| `EXTENSION_URL` | `http://localhost:<port>` | Public address of this app. The backend reads it too, for the manifest's `remote` |
| `WEB_APP_URL`   | `http://localhost:3000`   | The one origin allowed (CORS) to load the remote                                  |

## How the web app finds it

`payment` is a first-party extension, not a core one: it is registered in IAM with the address of its `manifest.yaml` (`POST /v1/iam/extensions`, then approved) and each company enables it. Nothing registers it yet. The backend serves the manifest at `/manifest.yaml`; the file is `../manifest.yaml`.

### Follow-up (not built)

**Registration.** The manifest now has menu entries for `/payment/ar` and `/payment/ap`, so the web
app loads the extension for those paths once IAM registers and approves it. `web.app` still has its
own payment screens under its finance routes; retiring them is `web.app`'s decision.

**Links to other extensions.** Only the flow bar links out: to invoices and bills (invoicing),
sales and purchase orders (order), and deliveries and goods receipts (fulfillment), at the routes in
`chainPaths` (`remote/router.ts`). Keep them in step with those extensions' routers. Journal entries
and the documents named elsewhere on a page are not linked. No route agreement exists with the host
yet.

## Layout

```
extension.json              key, route, port
app/page.tsx                index page
proxy.ts                    CORS for /mf/*
lib/config.ts               public URL and web app origin
rsbuild.config.ts           builds remote/ into public/mf/, or the standalone mock host
scripts/run.mjs             runs the processes of pnpm dev and pnpm start
remote/Routes.tsx           the exposed module: page switch
remote/router.ts            app paths and path matching
remote/messages.ts          every text, en and id
remote/host.tsx             the host's props and texts, as a context
remote/permissions.ts       the manifest's permission keys, and what they allow
remote/api/                 typed calls over apiFetch, and the hooks that load them
remote/lib/                 money (bigint), formatting, flash notices, URL filters, forms
remote/components/          party picker and name, status badge, apply dialog, vendor payment view
remote/pages/               one file per page
remote/hosted.ts            entry of the build for the host
remote/standalone/          mock host (never part of the hosted build)
```

## Writing pages

- `Routes` receives the whole pathname in `path`. Add a page in `router.ts` and `Routes.tsx`.
- Navigate with the `Link` and `navigate` props, never `window.location`.
- Do not add a `UiProvider` or `ExtensionScope` outside `remote/standalone/`: the host provides both.
- Call the platform API with the `apiFetch` prop only. Do not set `Authorization`. Show failures
  with `QueryError`. A new endpoint also needs a canned answer in `remote/standalone/mock-api.ts`.
- Permissions only hide controls; the service enforces access.
- Every text goes in `messages.ts` in both languages.
- The host's React and `@zerpto/ui` are used at run time, whatever versions are installed here.
- A portal you render yourself needs `useExtensionScope()`; see the `web.ui` README for this and the
  other CSS rules.

## Deploy

Run `pnpm build`, then `pnpm start` with `EXTENSION_URL=https://<public address>` and
`WEB_APP_URL=<web app origin>`. Don't let a proxy or CDN cache `mf-manifest.json` and
`manifest.yaml` for long; the files under `mf/static/` carry content hashes.
