# Start a new application

[← README](../README.md) · [Template backend](../template/backend/README.md) · [Reference backend](../reference/backend/README.md)

The template (`template/`) is the starting point for a new application on `wernyx`, `wernyx-resource` and the `@wernyx/*` Angular libraries ([wernyx-angular](https://github.com/wixet-com/wernyx-angular)). Its backend already has what every application needs, with its tests: identity (the local user provisioned on first access, `GET /me`, the `whoami` tool), account deletion (`DELETE /me`), the MCP server, the published contract, and one resource owned by the user, `notes`, declared with `wernyx_resource::resource!`. Its frontend is a minimal Angular app with the API client generator, the same-origin proxy and Playwright configured. A new application is a copy of the template: it adds its own resources next to `notes`, then removes `notes`.

The reference application (`reference/`) shows, with tests, the patterns the template leaves out: custom operations, singular and nested resources, public routes, hybrid search, conflicts between modules, and the Angular screens for all of them. The harness CI builds both against the pinned libraries, so both stay compiling.

Paths below are relative to the application's root. In the application, this guide and the reference are at `.wernyx/wernyx-starter/` once `./dev prepare` has run.

## 1. Create the application

From a checkout of wernyx-starter, select the profile you want. This tutorial uses Angular, the local services, and the notes example:

```sh
./new-app --no-interactive --frontend --postgres --better-auth --notes tasks
cd ../tasks
./dev doctor                 # fetches the pinned libraries and checks the local toolchain
./dev up                     # starts the stack and serves the initial page
```

The default project is an API with the native toolchain, external PostgreSQL and identity, and no example resource. See [the generator options](../README.md#create-a-project) to add Angular, the local services, the notes example, or OpenSpec. Skip the Angular steps for an API-only project. If you omitted the notes example, use the module in the pinned starter's `template/backend/` as the reference when implementing your own resource.

The generator copies the selected application files, the CI workflow, the rules and a launcher. The launcher fetches the starter and any Angular revisions pinned in `tooling/dependencies.lock`. Cargo resolves the Rust libraries from the revision declared in `backend/Cargo.toml` and recorded in `backend/Cargo.lock`. Shared tooling and guides are available in the ignored `.wernyx/` directory. Scaffold files must match the pinned commit, so `new-app` refuses to use uncommitted changes to them.

Then describe the application in `backend/Cargo.toml`: `description` (it appears in the OpenAPI `info` and the MCP `serverInfo`), `version` and `license`, and regenerate what carries the name:

```sh
./dev generate               # Cornucopia, Cargo.lock, contract/, the Angular client
cd backend                   # optional: needs the tools below
just check
just test-postgres 55419     # needs Docker; a disposable PostgreSQL 18
```

The runner uses the selected host or Docker toolchain. Use `./dev up --docker` or `./dev up --native` to override it for one run. The same flags work with `doctor`, `schema`, `generate` and `verify`. External databases must already have the desired schema. Export `WERNYX_SCHEMA_DATABASE_URL` to regenerate the queries and contracts against that database without applying DDL or provisioning a PostgreSQL container.

The `just` recipes are for focused work on the backend outside the container; they need Rust, `just`, `cargo-hack`, `cargo-deny` and, for `test-postgres`, `pg-schema-diff` and `cornucopia` 1.0.1. `just test-postgres` also checks that `crates/database` matches what Cornucopia generates from `sql/`, and that the schema converges with pg-schema-diff. `./dev verify --fixtures` runs the same checks with the selected toolchain, plus the frontend, if there is one, and its browser suite. Plain native `./dev verify` runs the Rust checks without starting services. Add Playwright tests for the screens you build.

## 2. Add your first resource

A resource that belongs to the user (each user sees and changes only theirs) is a copy of `notes`. The steps use `tasks`, a `Task` with a `title` and a `due` date; replace them with yours. Commands run in `backend/` unless they start with `./dev`.

### 2.1 Copy the module and rename it

```sh
cp -r src/modules/notes src/modules/tasks
cp sql/queries/notes.sql sql/queries/tasks.sql
cp src/modules/note_integration_tests.rs src/modules/task_integration_tests.rs
find src/modules/tasks src/modules/task_integration_tests.rs sql/queries/tasks.sql -type f | xargs sed -i \
  -e 's/Notes/Tasks/g' -e 's/notes/tasks/g' -e 's/Note/Task/g' -e 's/note/task/g'
```

On macOS, use `sed -i ''`. In `src/modules/mod.rs`, add `pub mod tasks;` and, under `#[cfg(test)]`, `mod task_integration_tests;`. The module compiles as soon as the table and the queries exist; the fields come next.

### 2.2 Table and queries

In `sql/schema/schema.sql`, add the table under its own `-- Module: tasks` marker (`tests/architecture.rs` reads it: only `sql/queries/tasks.sql` may use the table). Copy the `notes` table and keep its rules:

- `id UUID PRIMARY KEY DEFAULT uuidv7()`; PostgreSQL generates the id.
- `user_id UUID NOT NULL` with a named foreign key to `users(id)` and `ON DELETE RESTRICT`: deleting a user never deletes their data behind the account process's back.
- A text a request writes is `VARCHAR(n)` with the same `n` as its `#[validate(length(max = n))]`.
- An index `(user_id, id)` and one `(user_id, <field>, id)` per sortable field.

Dates are `chrono` types in the generated crate: `NaiveDate` for `DATE` and `DateTime<FixedOffset>` for `TIMESTAMPTZ`. To use them in the module, add `chrono` to `backend/Cargo.toml` and its feature to the two crates that describe the fields (keep the versions they have):

```toml
chrono = { version = "0.4.44", default-features = false, features = ["serde"] }
utoipa = { version = "6.0.0", features = ["chrono", "uuid"] }
schemars = { version = "1.2.3", features = ["chrono04", "uuid1"] }
```

`chrono` accepts years PostgreSQL does not: validate the range of a date a request writes, or an absurd year answers `500`.

Then change the fields in `sql/queries/tasks.sql`. Each listing query (`list_tasks_by_<field>_<direction>`) follows the stable template of `wernyx::guides::pagination` with no shortcuts; `postgres_list_query_plans` rejects one whose plan does not use the index.

Regenerate the generated crate with `./dev schema`: it applies the schema to a disposable database, runs Cornucopia and updates `Cargo.lock`. After any later change to `Cargo.toml`, run it again (or `./dev generate`): `up` and `verify` build with the lock as it is. Never edit `crates/database` by hand. See [database schema](../template/backend/docs/ai/database-schema.md) to apply the schema to a database.

### 2.3 The Rust module, layer by layer

Each file of the copy has one job; change the fields in each and leave the structure as it is.

| File | What changes |
|---|---|
| `domain/model.rs` | `Task` (the output: `Serialize`, `ToSchema`, `JsonSchema`), `NewTask` and `TaskChanges` (`Option` per field). |
| `domain/repository/pagination.rs` | `TaskFilters` (the client's filters, never the owner) and `wernyx::keyset!` with the sortable fields and their types. |
| `domain/repository.rs` | Nothing, unless the module needs more than the CRUD and `delete_by_owner`. |
| `infrastructure/postgres_repository.rs` | The mapping from the generated rows, and the listing `match` over every sort and direction. |
| `features/requests.rs` | The request DTOs, with their rules written once in `#[validate]` (`#[wernyx::dto]` documents them in OpenAPI) and their `From` conversions. |
| `features/mod.rs` | `resource!`: the path, the operations the resource offers, and the descriptions agents read (the `///` on each operation). |
| `application/use_cases.rs`, `api.rs` | Nothing for a plain CRUD; rules beyond ownership go here as `UseCases` methods. |
| `router.rs` | Nothing. |

`resource!` generates every operation it lists, REST and MCP, from that one declaration: there are no handler files for a plain CRUD. Read `wernyx_resource::guides::resources` for what it accepts.

### 2.4 Compose it

All of it is in `src/bootstrap/mod.rs`; no other module changes.

- Build `PostgresTaskRepository` in `build_app` and pass it to `compose`, next to the notes repository. `contract_tests.rs` and the integration tests (`note_integration_tests.rs`, `task_integration_tests.rs`) call the same `compose`, so they check what the application serves: pass both repositories there too.
- In `compose`, merge `tasks::router::endpoints(...)`, and give `account` the data of both modules as a tuple. `DELETE /me` deletes it in that order, then the user. Without it, deleting an account with tasks answers `409 user_in_use`.

```rust
let account = account::router::endpoints(
    users::api::service(user_repository.clone()),
    (
        notes::api::service(note_repository.clone(), signer.clone()),
        tasks::api::service(task_repository.clone(), signer.clone()),
    ),
    auth.clone(),
);
users::router::endpoints(user_repository, auth.clone())
    .merge(notes::router::endpoints(note_repository, signer.clone(), auth.clone()))
    .merge(tasks::router::endpoints(task_repository, signer, auth))
    .merge(account)
```

`tasks::api::service` exists because the copy implements `users::api::OwnedData` in `tasks/api.rs`.

### 2.5 Tests

The copy already brings the module's tests (`src/modules/tasks/tests.rs`): adjust the fields and the expected counts. What they check, so nothing is copied per operation:

- `OwnedResource` (`wernyx_resource::testing`) over the module's endpoints: authentication, isolation between users, owner and id fields, cursor binding and `mcp:write`, for every operation and tool. The test asserts how many it checked.
- The module's own rules: validation, normalization, filters and sorting, with the router and `McpTestClient`.

Then the application-wide checks:

- `src/modules/task_integration_tests.rs`, the copy, runs `OwnedResource` over the PostgreSQL repository, so the owner scope of the SQL is checked too: adjust its fields, also in the statements it runs directly.
- `src/modules/column_limits_tests.rs`: add each limited request field to `STORED_IN` (`"TaskCreateRequest.title"` → `"tasks.title"`). The test fails until you do.
- `src/bootstrap/contract_tests.rs`: every operation still needs a user, so the list of public operations stays empty.

Regenerate the contract and the client, and run everything:

```sh
./dev generate
git diff backend/contract/  # what clients and agents will see
./dev verify --fixtures
```

### 2.6 Remove `notes`

When the application no longer needs the example resource, delete it in one change:

- `src/modules/notes`, `sql/queries/notes.sql` and the `notes` table in `schema.sql`, then `./dev schema`.
- `pub mod notes;` in `src/modules/mod.rs`, and its repository, endpoints and tuple element in `src/bootstrap/mod.rs` and `contract_tests.rs`.
- `note_integration_tests.rs` and its line in `src/modules/mod.rs`, its repository in `task_integration_tests.rs`, its rows in `column_limits_tests.rs`, and the notes data in `query_plan_tests.rs`.
- The fake notes of `account/features/mod.rs` (they stand for the user's data: rename them after your module) and the comments that name the notes in `users/infrastructure/`.
- `description` in `backend/Cargo.toml`, if it still describes the template.
- The notes references in the root `AGENTS.md`, `backend/AGENTS.md`, `backend/README.md` and `backend/docs/`.

If `./dev up` already created the `notes` table in the local database, `up` refuses to delete it. Run `./dev clean data` to remove the application database before starting again. Better Auth accounts remain available.

Then run `./dev generate`, and look for what is left:

```sh
grep -rniE '\bnotes?\b|note_|_note|[a-z]Note|Note[A-Z]' AGENTS.md backend --exclude-dir=target
```

`tests/architecture.rs` only uses the name as an example.

`./dev verify --fixtures` (or `just check` and `just test-postgres`) tells you if something still uses it.

## 3. Beyond an owned CRUD

Each pattern has a tested reference in the reference backend. Follow it, and read the guide it names before writing the code:

| You need | Reference in `.wernyx/wernyx-starter/reference/backend/src/modules` | Guide |
|---|---|---|
| An operation with rules of its own (REST and MCP) | `products/features/duplicate_product.rs`, listed in `custom` | `wernyx_resource::guides::operations` |
| One item per user | the profile: `users/features/profile.rs` (`singular`) | `wernyx_resource::guides::resources` |
| Items inside one of the user's items | the variants: `products/features/variants.rs` (`parent`) | `docs/ai/nested-resources.md` there |
| A public route, or one with an optional user | the users CRUD (`users/features/*.rs`), listed in `contract_tests.rs` | `wernyx::guides::authentication` |
| Substring search on a table that is not scoped by owner | `list_users_*` in `sql/queries/users.sql` (`pg_trgm`) | `wernyx::guides::pagination` |
| A `409` conflict | `UserInUse` in `users/api.rs`, `InUse` for a parent with children | `wernyx::guides::errors` |
| An operation over several modules | `account` (`GET /me/summary`, `DELETE /me`) | `wernyx::guides::application_structure` |
| A business metric | `users.provisioned` (`users/infrastructure/metrics.rs`) | `wernyx::guides::metrics` |
| Angular screens: lists, forms, sign-in, errors | `.wernyx/wernyx-starter/reference/frontend/src/app` | `.wernyx/wernyx-angular/docs/` |
| Browser tests against the real stack | `.wernyx/wernyx-starter/reference/frontend/e2e` | — |

## 4. GitHub and CI

`.github/workflows/verify.yml` runs `./dev verify --docker --fixtures` on a fresh PostgreSQL. Local verification uses the host toolchain by default. Update both Rust dependencies to the same Git revision in `backend/Cargo.toml` and refresh `backend/Cargo.lock`. The starter and Angular revisions are updated in `tooling/dependencies.lock`.

`just contract-compat <base>` (in `backend/`) fails on a breaking change to `contract/openapi.json` unless `Cargo.toml` has a new major version (minor in `0.x`): see [compatibility](../template/backend/docs/api.md#compatibility). Deployment (Lambda or HTTP), observability and Sentry are in [deployment and observability](../template/backend/docs/operations.md).

## 5. Optional workspace layout for larger applications

Consider extracting a module's use cases into a Rust library crate when they need to serve multiple entry points, such as a Wernyx API and a server-rendered Leptos UI. The template's existing module structure already places use cases behind the handlers and gives you a place to start. Extract the application-specific functionality when a second caller needs it.

One possible layout for the notes example is a single Cargo workspace:

```text
backend/
  Cargo.toml
  src/main.rs               # Application startup and composition
  crates/
    notes-core/             # Note types, use cases, errors and repository traits
    notes-postgres/         # PostgreSQL repository using the generated queries
    notes-api/              # Axum routes, OpenAPI and MCP tools with Wernyx
    notes-web/              # Optional Leptos pages and server-side form actions
```

`notes-core` is the application's reusable library. Define its inputs, results and repository traits in terms of the application. `notes-postgres`, `notes-api` and `notes-web` depend on it. The startup code constructs the repository, configures authentication and wires each entry point. Wernyx supplies authentication and local user resolution through the application's resolver, along with HTTP execution, OpenAPI and MCP support for the API.

For example, the `create_note` use case accepts a trusted local actor and the note input. The REST handler, MCP tool and server-side form action resolve the actor from the authenticated session or credential and validate their input before calling the shared operation. The use case applies the business rules and passes the owner's identity to the repository, which scopes the database operation to that owner. Each entry point maps the result to its own response.

The API crate can use `#[wernyx_resource::operation]` to expose one application operation over REST and MCP. Wernyx Resource's generic CRUD and repository traits are also available when you choose its conventions for your use cases. Using those traits in `notes-core` makes `wernyx-resource` a dependency of the reusable crate. Define application-specific traits and errors there if you want to reuse it independently of Wernyx.

With one server process, the API and Leptos actions can call the same Rust use cases directly. In a separate deployment with the API owning the data, the Leptos server can call the API over HTTP. Keep the crates in one workspace while they share a release cycle. Extract `notes-core` to a separate repository when multiple projects need to depend on and version it independently.
