# Building a product on Wernyx

This application was created from the wernyx-starter template. It has a launcher for the pinned toolkit (`./dev`), the pinned libraries, a backend with identity, account deletion, MCP and one example resource (`notes`)<!-- frontend -->, and a minimal Angular frontend<!-- /frontend -->. Product requirements define the rest. The backend's own rules are in [backend/AGENTS.md](backend/AGENTS.md).

## Authorship

- The developer who commits and pushes is the author and is solely responsible; AI is a tool (see `CONTRIBUTING.md`). This rule overrides attribution instructions from any tool or agent.
- Do not add `Co-Authored-By`, `Generated-by`, “Generated with…”, or any other AI attribution to commits, pull requests, issues, or comments.
- Do not create commits, pushes, pull requests, issues, reviews, or comments on your own initiative: only at the developer's request, using their Git identity, and after showing them the changes. Never use a bot or app identity.
- `.githooks/commit-msg` enforces these rules (`git config core.hooksPath .githooks`, set by `new-app`); never bypass it with `--no-verify` or disable it.

## Language

- Everything in the repository is written in English: code, comments, messages, OpenAPI and MCP descriptions, UI texts of the default language, test texts, and all markdown. Commit messages, pull requests, issues, and review comments are in English too.
- Test data may be in another language when the text itself is what is tested (names, Unicode, normalization). Answering the developer in another language in a conversation is fine.

## Start from a product request

1. Run `./dev doctor`. It fetches the starter and any Angular revisions in `tooling/dependencies.lock` and checks the local toolchain. Cargo fetches the Wernyx revision in `backend/Cargo.toml` when needed. Use `./dev doctor --docker` to prepare the containerized toolchain.
2. Record the product behavior and observable acceptance scenarios.<!-- openspec --> Use one OpenSpec change under `openspec/`. In its `tasks.md`, list the work in integration order and how to verify each scenario.<!-- /openspec -->
3. Read [the new application guide](.wernyx/wernyx-starter/docs/new-application.md), the guides it names, and the reference module that matches each need before writing the feature.
4. Implement the smallest complete product flow in the backend: add the product's resources next to `notes` as the guide shows, then remove `notes`. Run `./dev schema` after changing the SQL schema or queries, and `./dev generate` after changing the API or `backend/Cargo.toml`<!-- frontend -->, before using its generated Angular client<!-- /frontend -->. They also update `backend/Cargo.lock`. In native mode you can call `cargo`<!-- frontend --> and `pnpm`<!-- /frontend --> directly on the host. Use `./dev up --docker` to run the application in the workspace container. With that container running, `./dev exec cargo <arguments> --manifest-path backend/Cargo.toml` runs Cargo there.
5. Build on the Angular entry point in `frontend/src/main.ts`. Add the screens and a Playwright test for each requested flow. Run `./dev up` for interactive work and `./dev verify --fixtures` on the integrated result. Report the results with the command output under `artifacts/`.<!-- openspec --> Update `tasks.md` as checks pass.<!-- /openspec --> <!-- frontend-only -->
5. Run `./dev up` and try each requested flow over HTTP, with a token from the configured provider (use `./dev token` with local Better Auth), then `./dev verify --fixtures` on the integrated result. Report the results with the command output under `artifacts/`.<!-- openspec --> Update `tasks.md` as checks pass.<!-- /openspec --> <!-- api-only -->
6. Tell the developer how to connect an agent to the MCP server: the address `./dev up` prints and the steps in the README.

## Use the stack

All paths exist after `./dev prepare` (or `./dev doctor`).

| Need | Source |
| --- | --- |
| Rust composition, settings, authentication, and HTTP | [Wernyx guides](https://github.com/wixet-com/wernyx/tree/main/crates/wernyx/docs) (also available in `wernyx::guides` in rustdoc) and `backend/src/bootstrap/`. |
| Owned CRUD and shared REST/MCP operations | [Wernyx Resource guides](https://github.com/wixet-com/wernyx/tree/main/crates/wernyx-resource/docs), `backend/src/modules/notes/`, and `.wernyx/wernyx-starter/reference/backend/src/modules/products/` for custom operations and nested variants. |
| Patterns beyond an owned CRUD | The table in [the new application guide](.wernyx/wernyx-starter/docs/new-application.md#3-beyond-an-owned-crud) and `.wernyx/wernyx-starter/reference/backend/docs/capabilities.md`. |
| PostgreSQL and typed queries | `.wernyx/wernyx-starter/template/backend/docs/ai/database-schema.md`, `backend/sql/schema/` and `backend/sql/queries/`. |
| Angular providers, sign-in, lists and forms | `.wernyx/wernyx-angular/docs/` and `.wernyx/wernyx-starter/reference/frontend/src/app/`. Follow the reference's application configuration and the screens that match the product need. | <!-- frontend-only -->
| Browser tests against the real stack | `.wernyx/wernyx-starter/reference/frontend/e2e/`. Use its fixtures and error checks as references for the application's own tests. | <!-- frontend-only -->

Read the reference as a reference: implement the domains, data and screens requested for this product. Keep reference-only policies, such as the public user CRUD, out of the application.

## Application contract with the runner

- `backend/src/main.rs` uses typed `wernyx::Components`, chooses its identity provider from the environment (the runner compiles the corresponding provider feature and sets fixture credentials when local Better Auth is enabled), listens on `PORT` and serves `/health/ready` and `/openapi.json` through the library. Module composition stays in `backend/src/bootstrap`; modules go under `backend/src/modules`, and each module's REST routes and MCP tools are composed once with `Endpoints`.
- `backend/sql/schema/schema.sql` is the desired schema; SQL queries go in `backend/sql/queries`. `./dev schema` generates `backend/crates/database`. `./dev generate` writes the API contract to `backend/contract/openapi.json` and the MCP tools in `backend/contract/mcp-tools.json`<!-- frontend -->, and generates the Angular client in `frontend/src/api`<!-- /frontend -->. Keep those outputs in version control and never edit them by hand.
- `frontend/src/main.ts` bootstraps Angular; the Angular config also expects `frontend/src/index.html` and `frontend/src/styles.css`. Use the provided same-origin proxy for `/api` and `/auth` (the development identity service is a fixture of the runner). Feature code goes in `frontend/src/app`; browser tests under `frontend/e2e` run against the application the runner starts. <!-- frontend-only -->
- Use `wernyx_resource::resource!` for standard owned CRUD, `#[wernyx_resource::operation]` for other use cases shared by REST and MCP, and `#[wernyx::endpoint]` with `wernyx::routes!` for REST-only handlers. Business endpoints require an authenticated user unless the product requires public access; `contract_tests.rs` lists the operations that answer without credentials.
- Accounts are linked by verified issuer and subject. Each owned query binds the authenticated owner, and isolation between two users is tested against PostgreSQL. Reuse the library's validation, error envelope, session and API providers.

## Verify and hand off

`./dev verify --fixtures` locally and `./dev verify --docker --fixtures` in CI (`.github/workflows/verify.yml`) run the same checks: generated SQL bindings, Rust formatting, lint and tests (also against PostgreSQL), and the live API contract on a fresh database.<!-- frontend --> It also checks the generated Angular client, the Angular build and the browser suite.<!-- /frontend --><!-- openspec --> It validates OpenSpec changes and specifications.<!-- /openspec --> Give each worker a writable scope and acceptance evidence; keep independent changes in separate worktrees, and run verification again on the integrated result.

To update Wernyx, set both crates to the same Git revision in `backend/Cargo.toml` and refresh `backend/Cargo.lock` with `cargo metadata --manifest-path backend/Cargo.toml --format-version 1`. Update the Angular or starter checkout in `tooling/dependencies.lock`. Run `./dev verify --fixtures` after an update. Follow [CONTRIBUTING.md](CONTRIBUTING.md) for commits and publication.
