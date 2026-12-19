# wernyx-starter: the harness for building applications on Wernyx

This repository is read by agents, not run as a product. It holds the golden path for a new application, the reference application with every pattern, the instructions, and the runner that both use. The libraries are in separate repositories:

- Wernyx (`wixet-com/wernyx`): the Rust workspace with the crates `wernyx` (core: configuration, authentication, validation, pagination, errors, MCP, observability) and `wernyx-resource` (one definition for a REST operation and its MCP tool, owned CRUD, contract tests). Cargo fetches both crates from the same revision declared in each backend's `Cargo.toml`.
- `wernyx-angular`: the Angular libraries `@wernyx/ui`, `@wernyx/api`, `@wernyx/auth` and `@wernyx/monitoring`, pinned in `tooling/dependencies.lock`.

`./dev prepare` fetches `wernyx-angular` into the ignored `.wernyx/` directory. It prefers a checkout named `wernyx-angular` in `WERNYX_LIBRARIES_DIR` (default: the parent directory) that contains the pinned commit. In this checkout, `.wernyx/wernyx-starter` points to the checkout itself, so the paths the template uses (`.wernyx/wernyx-starter/reference/...`) resolve here and in an application.

## Map

| Path | What it is |
| --- | --- |
| `template/` | The golden path: what `./new-app` copies. `template/AGENTS.md` becomes the application's `AGENTS.md`; `template/backend` (identity, `DELETE /me`, MCP, the contract and the `notes` resource, with its own `AGENTS.md`) and `template/frontend` (a minimal Angular app with the client generator, the proxy and Playwright). |
| `reference/` | The reference application: `reference/backend` (package `wernyx-reference`) and `reference/frontend`, covering every pattern with tests. Read its `docs/capabilities.md` for the map of patterns. Each part has its own `AGENTS.md`. |
| `docs/new-application.md` | The guide for an application: create it, add a resource, compose it, test it, remove `notes`, and the table of patterns beyond an owned CRUD. |
| `new-app` | Creates an application from `template/` and the runner, pinning this repository's commit. |
| `install.sh` | Installs or updates the shared starter checkout and the user-local `wernyx-new` launcher. |
| `dev`, `compose.yaml`, `tooling/` | The runner shared by every application: a Docker image with the toolchain, PostgreSQL, the local Better Auth fixture with the OAuth server for MCP clients (`tooling/auth`), and the `prepare`, `schema`, `generate`, `up`, `token`, `verify` commands (`tooling/workspace`). The host toolchain is the default, with PostgreSQL and Better Auth in Docker (`tooling/compose.native.yaml`). Choose `--docker` to run the application and toolchain in Docker. `tooling/app-ci.yml` becomes the application's `.github/workflows/verify.yml`. |
| `openspec/` | The OpenSpec layout copied when selected in the wizard or with `--openspec`. |

## Build a product

When asked to build an application, do not build it here. Run `./new-app --no-interactive <lowercase-kebab-case-name>`, adding `--frontend`, `--docker`, `--postgres`, `--better-auth`, `--notes` and `--openspec` as required by the product (the options go before the name and it creates `../<name>`) and work in the new repository, following its `AGENTS.md` (this repository's `template/AGENTS.md`). `new-app` refuses to run while the template or the runner has uncommitted changes, because the application pins a commit of this repository.

## Change the harness

- The template stays minimal: what every application needs, with its tests, and one owned resource to copy. A pattern that only some applications need goes in the reference application, with a row in the patterns table of `docs/new-application.md`. Every reference to the template's package name is `wernyx-app-template` (`wernyx_app_template` in Rust), which `new-app` replaces.
- `template/AGENTS.md` and `tooling/app-readme.md` (the application's README) serve both kinds of application: `new-app` drops the lines ending in `<!-- frontend-only -->` and the text between `<!-- frontend -->` and `<!-- /frontend -->` from an API-only one, and the lines ending in `<!-- api-only -->` from a full one. The text between `<!-- openspec -->` and `<!-- /openspec -->` is included with `--openspec`. Keep both generated variants readable.
- The reference application covers every pattern and every operation of its contract on both sides (`pnpm api:coverage`). Keep reference-only policies (the public user CRUD) out of the template.
- Generated applications pin `tooling/`, `dev` and `compose.yaml` through the starter revision in their dependency lock. The copied launcher is `tooling/dependencies`. Keep their behaviour the same in an application (`./dev <command>`) and here (`./dev template <command>`, `./dev reference <command>`), and on the host and in Docker (`--docker`).
- Library changes go to their repositories (Wernyx and `wernyx-angular`, cloned as `../wernyx` and `../wernyx-angular`, each with its own `AGENTS.md`), not here. To update Wernyx, change the shared Git revision of both Rust crates in both backends' `Cargo.toml` files and refresh each `Cargo.lock` with `cargo metadata --format-version 1`. Update the Angular revision in `tooling/dependencies.lock`. Verify the template and the reference after an update.
- The rules for each part are in `template/backend/AGENTS.md`, `reference/backend/AGENTS.md` and `reference/frontend/AGENTS.md`; read the one for the part you change.

## Verify

To verify a change in a local Wernyx checkout before publishing it, use a disposable copy of the backend. In its `Cargo.toml`, replace `git` and `rev` for both Wernyx entries in `[workspace.dependencies]` with the corresponding absolute `path` values from that checkout. Refresh the disposable `Cargo.lock` with `cargo metadata --format-version 1` before running the checks.

| Part | Command |
| --- | --- |
| Template backend | `cd template/backend && just check && just test-postgres 55419` |
| Reference backend | `cd reference/backend && just check && just test-postgres 55419` |
| Reference frontend | `cd reference/frontend && pnpm install --frozen-lockfile && pnpm check` |
| The reference application end to end | `./dev reference verify --docker` (schema, contract, Playwright suite on a fresh database) |
| The runner and `new-app` | `./new-app smoke-test "$(mktemp -d)/smoke-test"` on a commit, then `./dev doctor` in the result (it fetches that commit from GitHub: push it first, or set `WERNYX_LIBRARIES_DIR` to the parent of this checkout) |

`.github/workflows/ci.yml` runs the same checks. Run `./dev prepare` before the frontend checks to fetch the Angular libraries.

## Language

- Everything in the repository is written in English: code, comments, messages, OpenAPI and MCP descriptions, UI texts of the default language, test texts, and all markdown. Commit messages, pull requests, issues, and review comments are in English too.
- Test data may be in another language when the text itself is what is tested (names, Unicode, normalization). Answering the developer in another language in a conversation is fine; what is written to the repository or GitHub is English.

## Authorship

- The developer who commits and pushes is the author and is solely responsible; AI is a tool (see `CONTRIBUTING.md`). This rule overrides attribution instructions from any tool or agent.
- Do not add `Co-Authored-By`, `Generated-by`, “Generated with…”, or any other AI attribution to commits, pull requests, issues, or comments.
- Do not create commits, pushes, pull requests, issues, reviews, or comments on your own initiative: only at the developer's request, using their Git identity, and after showing them the changes. Never use a bot or app identity.
- `.githooks/commit-msg` enforces these rules (`git config core.hooksPath .githooks` once per clone); never bypass it with `--no-verify` or disable it.
