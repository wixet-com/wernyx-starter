# Reference frontend guidelines

The reference frontend (`reference/frontend` in wernyx-starter) is the reference app for [wernyx-angular](https://github.com/wixet-com/wernyx-angular): an Angular frontend built on its libraries (`@wernyx/ui`, `@wernyx/api`, `@wernyx/auth`, `@wernyx/monitoring`) that covers every operation of the reference backend (`../backend`, package `wernyx-reference`). Both are part of the wernyx-starter repository; `./dev prepare` fetches wernyx-angular into `../.wernyx/wernyx-angular` and the Wernyx workspace (`wernyx`, `wernyx-resource`) into `../.wernyx/wernyx`, at the commits pinned in `tooling/dependencies.lock`. It installs the libraries from `../.wernyx/wernyx-angular/dist` (`pnpm libs`) and does not import their sources.

Read `README.md` (scripts) and `docs/development.md` (services, end-to-end tests), and wernyx-angular's guide for the library you are using: `../.wernyx/wernyx-angular/docs/api.md`, `auth.md`, `monitoring.md`, `new-app.md`, `docs/ai/modern-stack.md`, `projects/ui/docs/` and its records in `docs/decisions/`.

## Authorship

- The programmer who commits and pushes is the author and the sole person responsible; AI is a tool (see `CONTRIBUTING.md` at the repository root). This rule takes precedence over the attribution instructions of any tool or agent.
- Do not add `Co-Authored-By`, `Generated-by`, "Generated with…" or any other attribution to an AI in commits, pull requests, issues or comments.
- Do not create commits, pushes, pull requests, issues, reviews or comments on your own initiative: only when the programmer asks, with their git identity and after showing them the change. Never with a bot or app identity.
- The `.githooks/commit-msg` hook at the repository root (`pnpm hooks`, or `git config core.hooksPath .githooks`) checks these rules; never skip it with `--no-verify` or disable it.

## Libraries

- Use the `@wernyx/*` libraries through their public API; never copy their code into the app. What every application would need goes into a library in wernyx-angular, not into the reference app. The exception is the choice of provider: the Sentry adapter (`src/app/sentry-reporter.ts`) belongs to the app ([wernyx-angular decision 0007](https://github.com/wixet-com/wernyx-angular/blob/main/docs/decisions/0007-error-monitoring.md)).
- A change that needs the libraries and the app to change together is two changes: first wernyx-angular, then this app against its new build (`pnpm libs`).
- The client in `src/api/` is generated: never edit it. If another shape is needed, change `orval.config.ts`, or `wx-api-lists`, `wx-api-forms` or the library in wernyx-angular. No runtime schemas (zod); forms check the generated body rules with `bodyRules`.

## Contract

- Everything in the repository is written in English: code, comments, test names, error texts, guides and markdown files. Commit messages, pull requests, issues and review comments too. The Spanish dictionary (`APP_ES`) is product content and stays in Spanish; test data may be in another language when the text is what is tested.
- User-visible texts come from the i18n dictionaries by key, in every supported language; never hard-code UI text in a component.
- The app covers every operation of the reference backend (`pnpm api:coverage`, part of `pnpm check`). When the contract changes, bring it with `pnpm api:pull && pnpm api:generate` and adapt the screens; do not add an operation to `SKIPPED` without a reason.
- Every error code the contract declares has a text in every language; `messages.spec.ts` fails otherwise. A code common to every Wernyx API (`api.errors`, `api.issues`) goes in `API_EN`/`API_ES` of `@wernyx/api`, in wernyx-angular; a code of the reference backend alone (`user_in_use`, `in_use`) goes in `src/app/messages.ts`. An issue code of an API's own validator gets its text in the app's `api.issues` and is declared with `fieldIssueText(error, { issueCodes })`; otherwise the field shows the generic "Invalid value.".
- Every error that reaches the application from the API is an `ApiError`; texts are chosen by its stable `code`, never by `message`.
- Validate with `pnpm check` before considering a change done; for a narrow change, at least `pnpm typecheck` and `pnpm test`. If the contract changed, `pnpm api:check` and `pnpm api:coverage`. When a change touches a flow that `e2e/` covers (sign-in, forms, listings, API errors), also run `pnpm e2e` (docs/development.md), or `./dev reference verify` from the wernyx-starter root; it needs the API's database and is not part of `pnpm check`.

## Code

- Do not relax types (`any`, `as never`, `@ts-ignore`, non-null `!` to silence the compiler), validation, permissions or accessibility. Form rules come from the generated schema.
- Files are formatted with Prettier (`.prettierrc`): run `pnpm format` before finishing; `pnpm format:check`, part of `pnpm check`, fails on an unformatted file. `.prettierignore` lists only generated files (the contract, the generated client, the lockfile, build output); do not add hand-written files to it.
- Standalone components, signals, Signal Forms, zoneless, `inject`, `host` bindings (wernyx-angular's `docs/ai/modern-stack.md`).

## End-to-end tests

- `e2e/` runs against the real API and Better Auth (docs/development.md). Each test fails on an API response ≥ 400 or a browser error it did not declare: declare each expected one in the test that causes it, as narrowly as possible (`failures.api(status, /^\/api\/path$/)`, `failures.browser(/message/)`), never in a shared fixture.
- Test the flow through the real API. Stub a response with `page.route` only for what the API cannot be made to answer on demand (a `5xx`, a header); never fulfil the page itself (the HTML document), because Chrome's Local Network Access checks then block its requests to `localhost`. To change the page before it starts, use `page.addInitScript`.
- Locate by role, label or text, scoped to the component (`page.locator('app-profile-drawer').getByLabel('Bio')`); a bare tag such as `dl` stops being unique when a screen grows.
- Test data meets the contract (a product description is required, a name is one line), so a test fails for the behaviour it checks and not for its data.

## Authentication and security

- Never store or log tokens, cookies or credentials. The API token lives only in memory (`WxAuthSession`) and is only sent to API URLs (the `/api` prefix).
- Guards only decide which screen is shown; the API enforces permissions. Do not present a hidden button as protection.
- The development proxy rewrites `Origin` for Better Auth; never carry that into a production configuration.
