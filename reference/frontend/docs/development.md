# Local development with the reference backend and Better Auth

`./dev reference up` from the wernyx-starter root starts all of this (PostgreSQL, Better Auth, the reference backend and this app) in Docker Compose and prints the app's URL and the MCP server's. The steps below run each service natively.

## 0. The wernyx-angular libraries

The app installs `@wernyx/ui`, `@wernyx/api`, `@wernyx/auth` and `@wernyx/monitoring` from `../.wernyx/wernyx-angular/dist`, built from the [wernyx-angular](https://github.com/wixet-com/wernyx-angular) checkout that `./dev prepare` fetches from the wernyx-starter root, at the commit pinned in `tooling/dependencies.lock`. They are copied into `node_modules` (`dependenciesMeta.*.injected`), so they use this app's Angular and not a second copy:

```sh
pnpm libs            # builds the libraries in ../.wernyx/wernyx-angular and installs them here again
```

Run it after `./dev prepare` and whenever wernyx-angular changes: the copy in `node_modules` does not follow the sources. While working on both at once, `ng build ui --watch` in wernyx-angular plus `pnpm install` here picks up each rebuild.

## The services

The app needs two services. The browser only talks to the Angular server (`pnpm start`, port 4200), which forwards with `proxy.conf.mjs`:

| Path in the app | Target                                           | Variable                                     |
| --------------- | ------------------------------------------------ | -------------------------------------------- |
| `/api/*`        | the reference backend, without the `/api` prefix | `API_URL` (default `http://localhost:3000`)  |
| `/auth/*`       | Better Auth, at `/api/auth/*`                    | `AUTH_URL` (default `http://localhost:3001`) |

That way no CORS is needed and the session cookie stays on the app's origin.

### 1. Better Auth

Follow the [reference backend quickstart](../../backend/docs/quickstart.md): Better Auth with `emailAndPassword` and the `jwt` plugin with **EdDSA/Ed25519**, explicit `issuer`/`audience` and `name`/`email` in the token:

```ts
jwt({
  jwks: { keyPairConfig: { alg: 'EdDSA', crv: 'Ed25519' } },
  jwt: {
    issuer: 'http://localhost:3001',
    audience: 'http://localhost:3001',
    expirationTime: '15m',
    definePayload: ({ user }) => ({ name: user.name, email: user.email }),
  },
}),
```

#### Trusted origins

Better Auth rejects requests whose `Origin` is not in `trustedOrigins` (`INVALID_ORIGIN`; the app shows it as "sign-in unavailable"). The development proxy rewrites `Origin` to Better Auth's own so it works with its default configuration. **This is for development only.** In production:

- Serve the app and Better Auth on the same origin (`https://app.example.com/auth/*` → Better Auth), or
- add the app's origin to `trustedOrigins` and adjust the cookies (`SameSite`, domain) to that deployment.

### 2. The reference backend

With PostgreSQL running, `DATABASE_URL` and `CURSOR_HMAC_KEY` exported (steps 3 and 5 of its `docs/quickstart.md`) and the Better Auth preset:

```sh
export AUTH_PROVIDER='better-auth-jwt'
export AUTH_ISSUER='http://localhost:3001'
export AUTH_AUDIENCE='http://localhost:3001'
export AUTH_JWKS_URL='http://localhost:3001/api/auth/jwks'
export MCP_RESOURCE_URL='http://localhost:3000/mcp'
cargo run --no-default-features --features auth-better-auth-jwt
```

`MCP_RESOURCE_URL` is required at startup even if the app does not use MCP; it is the public URL of the API's `/mcp` endpoint.

The first access with a valid token creates the app user (`GET /me`) from `name` and `email`. Without those claims, the API answers `403`.

If the app is served from another origin without a proxy, the API needs `CORS_ALLOWED_ORIGINS` with that exact origin, and `provideWxApi({ baseUrl })` with the API URL.

### 3. The app

```sh
pnpm start
# other ports:
API_URL=http://localhost:8080 AUTH_URL=http://localhost:4000 pnpm start
```

Create an account on the sign-in screen ("Create one"); Better Auth signs you in right away.

## What the reference app covers

Every operation of the reference backend's contract has a screen; `pnpm api:coverage` fails if one is left out.

| Screen       | Operations                                                                                                                                                                                                                        |
| ------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Header       | `GET /me` (loads or creates the app user; its name is shown, and `403 account_not_linked` is explained once)                                                                                                                      |
| Products     | `GET /products` (filter, sort, cursor), `POST /products`, `PATCH /products/{id}`, `DELETE /products/{id}` (`409 in_use` while it has variants: the dialog offers to delete them first)                                            |
| Product page | `GET /products/{id}`, edit, duplicate (`POST /products/{id}/duplicate`) and delete; its variants with `GET /products/{product_id}/variants` (cursor), `POST /products/{product_id}/variants`, `PATCH` and `DELETE /variants/{id}` |
| Variant page | `GET /variants/{id}`, edit and delete                                                                                                                                                                                             |
| Users        | `GET /users` (search by first and last name, at least 3 characters), `POST /users` (returns the created user, which seeds its page's cache), `DELETE /users/{id}` (`409 user_in_use` if the user has products)                    |
| User page    | `GET /users/{id}`, delete                                                                                                                                                                                                         |
| Account      | `GET /me/summary`, the profile with `GET` and `PATCH /me/profile` (bio and language), latest products with `GET /users/{id}/products`, `DELETE /me` and sign out                                                                  |
| MCP          | No operation of the contract: it reads the address of the MCP server from the API's OAuth metadata (`/.well-known/oauth-protected-resource/mcp`) and shows how to connect an agent to it                                          |

The user directory is public in the reference backend ("demonstration only"); the app shows it signed in, but the API does not ask for the token.

## Connect an agent (MCP)

The app's MCP page has the commands for Claude Code, Codex, OpenCode and other agents. With `./dev reference up` they work as they are: the API's `/mcp` is published on `http://localhost:3000/mcp` and Better Auth, with the OAuth server agents need, on `http://localhost:3001`, both on loopback only. If a port is taken, choose another one:

```sh
WERNYX_REFERENCE_API_PORT=3400 WERNYX_REFERENCE_AUTH_PORT=3401 ./dev reference up
```

Accounts, agent registrations and authorizations are in memory: after a restart, create the account again and sign the agent in again (`claude mcp login wernyx-reference`, `codex mcp login wernyx-reference`, `opencode mcp auth wernyx-reference`). Running the services natively, Better Auth needs the OAuth server of [Local OAuth and MCP Inspector](../../backend/docs/local-mcp.md).

## End-to-end tests

`pnpm e2e` runs the Playwright suite in `e2e/` with Chromium (`pnpm e2e:install` downloads it once). By default it starts its own stack, on ports that do not clash with `pnpm start`:

| Service           | Port | How                                                                                                                                                                                         |
| ----------------- | ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Better Auth       | 3101 | `e2e/auth-server.ts`: the quickstart's configuration and the OAuth server for MCP clients, with an in-memory database and a new secret on every start, so each run begins with no accounts. |
| Reference backend | 3100 | `cargo run` in `E2E_API_DIR` (default `../backend`) with the Better Auth preset. The first build takes minutes.                                                                             |
| Sentry stand-in   | 3102 | `e2e/sentry-sink.ts`: keeps the events the app's Sentry SDK sends, so `e2e/monitoring.spec.ts` checks what leaves the browser.                                                              |
| The app           | 4300 | `ng serve`, with the proxy pointed at both and a Sentry DSN pointed at the stand-in.                                                                                                        |

It needs `DATABASE_URL`: the API's PostgreSQL with its schema applied (steps 2 and 3 of the reference backend quickstart). The local development database is fine: each test signs up a new account and deletes its app user at the end.

```sh
export DATABASE_URL='postgres://postgres:postgres@127.0.0.1:55418/wernyx_reference?sslmode=disable'
pnpm e2e
pnpm e2e --ui                         # Playwright's UI mode
E2E_BASE_URL=http://localhost:4200 pnpm e2e   # an app that is already running, with its own services; starts nothing
```

Each test fails if the API answers ≥ 400 or the browser logs an error where the test did not expect it (`failures.api(status, path)`, `failures.browser(message)`). Declare each expected failure in the test that causes it, as narrowly as possible (status and path), never globally. Run flows against the real API; stub a response with `page.route` only for what it cannot be made to answer on demand (a `5xx`, a header). Never fulfil the page itself (the HTML document) with `page.route`: Chrome's Local Network Access checks then block the page's requests to `localhost` (`ERR_BLOCKED_BY_LOCAL_NETWORK_ACCESS_CHECKS`). To change the page, use `page.addInitScript` (see `e2e/monitoring.spec.ts`). With `E2E_BASE_URL` the monitoring tests are skipped. On failure, `test-results/` keeps a trace (`pnpm exec playwright show-trace <file>`).

CI lives at the wernyx-starter root: its workflow (`.github/workflows/ci.yml`) runs the template checks, the reference backend's checks, `pnpm check` here, and `./dev reference verify`, which runs the reference application's full checks and this suite on a fresh PostgreSQL.

## Staying in sync with the reference backend

```sh
pnpm api:outdated                    # does openapi.json match ../backend/contract/openapi.json?
pnpm api:pull && pnpm api:generate   # bring the new contract and regenerate the client
pnpm check                           # types, the generated client and api:coverage point at what to adapt
```

## Common problems

| Symptom                                         | Cause                                                                                            |
| ----------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| "Sign-in is unavailable" when signing in        | Better Auth does not answer or rejects the `Origin` (check `AUTH_URL` and `trustedOrigins`).     |
| `403` on `/products` or `/me`                   | The token lacks `name`/`email` (`definePayload`), or `issuer`/`audience` do not match the API's. |
| Constant `401`                                  | The API cannot find the key: `AUTH_JWKS_URL`, or an algorithm other than EdDSA in Better Auth.   |
| The client does not compile after an API change | `pnpm api:pull && pnpm api:generate`.                                                            |
| A `@wernyx/*` change does not show up           | The copy in `node_modules` is the last one installed: `pnpm libs`.                               |
