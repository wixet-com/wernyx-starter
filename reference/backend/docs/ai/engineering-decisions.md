# Application architecture

## Shared guides

Canonical documentation for reusable conventions and the core's public interface lives in `wernyx`:

- [Application structure and composition](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/application-structure.md).
- [Configuration and startup](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/configuration.md).
- [Authentication](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/authentication.md).
- [Pagination](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/pagination.md).

The guides ship with the library and appear in `wernyx::guides` in rustdoc. Do not maintain full copies here. This document explains how they apply to this workspace's backend.

## Packages and composition

- `wernyx` (crate of the Wernyx workspace, fetched by `./dev prepare` into `../.wernyx/wernyx/crates/wernyx`, `path` dependency): reusable core with no dependency on this application's modules or SQL. Binary features forward to library features. It reexports crates used in its public API: the application uses `wernyx::axum` without a direct dependency, and `tests/architecture.rs` requires a single version of each reexported crate in `Cargo.lock`.
- `wernyx-resource` (crate of the same Wernyx workspace and commit, at `../.wernyx/wernyx/crates/wernyx-resource`, `path` dependency): operations defined once for REST and MCP, and the use cases of resources owned by the user.
- `crates/database/`: Cornucopia-generated crate; do not edit manually.
- `src/bootstrap/mod.rs`: `build_app(AppResources)` (`Resources<Database, Cursors, Auth, Mcp>`) creates the concrete user/product repositories, supplies the local user resolver, and composes each module's routes and tools (`compose`, which the contract test also uses) with `AuthService`; the MCP server uses the same resolver.
- `src/main.rs`: calls `wernyx::run(Components::new().database().cursors().auth().mcp().tracing_layer(...), bootstrap::build_app)`; declaring a component there is the only way to receive it in `build_app`. `run` reads configuration for declared components from the environment (listed in the `main` comment and [Application configuration](../configuration.md#environment-variables)). For values from a secrets manager, use `database_with(DatabaseConfig)` or `cursors_with(CursorSigner)`, without changing `build_app` or using `set_var`.
- Core extension points: configuration from code (`database_with`, `cursors_with`), configurable pool (`DATABASE_POOL_MAX_SIZE`, `DATABASE_POOL_TIMEOUT_SECONDS`; default 2 connections on Lambda), and tracing layers (`Components::tracing_layer`). There is no plugin registry or hooks around core HTTP layers: CORS, request IDs, panic handling, and timeouts have a fixed order. Error messages are fixed English text; `code` is the contract (decision in `wernyx::guides::errors`).
- `sql/schema/schema.sql`: desired schema state, applied with pg-schema-diff; no migrations. `sql/queries/`: Cornucopia queries. See [Database schema](database-schema.md).

The libraries live in their own repository (the Wernyx workspace, fetched into `../.wernyx/wernyx`), where they build and run tests independently of this application; wernyx-starter pins one commit of it in `tooling/dependencies.lock`. No library has been published to a registry.

## Standard module structure

Follow the [wernyx template and responsibilities](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/application-structure.md#standard-module-structure). Users and products are local references:

- `domain/model.rs`: models, shared with output where appropriate.
- `domain/repository.rs` and `domain/repository/pagination.rs`: contracts and specifications, without pool or Cornucopia types.
- `application/use_cases.rs`: use case methods; no delegation to `execute` next to the handler.
- `infrastructure/postgres_repository.rs`: PostgreSQL adaptation and result mapping.
- `features/<operation>.rs`: DTO and HTTP handler, with its method and path in `#[utoipa::path]` and `#[wernyx::endpoint]` right above it (the `security` comes from `CurrentUser`/`OptionalUser` in the signature), which lists only success and business responses (the core adds `400`/`401`/`403`/`413`/`415`/`422`/`500`/`503`); input is extracted with `ValidatedJson`, `ValidatedQuery` and `ValidatedPath`, and its DTO carries `#[wernyx::dto]`, so constraints and defaults are written once in `#[validate]`/`#[serde(default)]`; `router.rs` registers the handlers with `wernyx::routes!` (one call per path), never with `.route`, `.nest` or `#[derive(OpenApi)]` (checked by `tests/architecture.rs`). An operation that agents also reach is written once with `#[wernyx_resource::operation]`, which generates that handler and its MCP tool from a function calling `Crud` or a use case. The plain CRUD operations of a resource owned by the user have no file of their own: `features/mod.rs` declares them with `wernyx_resource::resource!` (wernyx-resource decision 0005), next to the request DTOs (`features/requests.rs`) and the operations with rules of their own (`custom`, such as `duplicate_product`). A resource with one item per user is declared `singular` (wernyx-resource decision 0006): the profile, in `users/features/profile.rs`. A collection inside the user's items declares its `parent` (wernyx-resource decision 0007): the product variants, in `products/features/variants.rs`.

Each module is a box: it owns its tables and exposes only `api.rs`. `users` has no module dependencies and exposes `AppUser` and the `Users` trait; it also owns `profiles`, created in the same statement as the user and deleted with it (`ON DELETE CASCADE` inside the module), so the profile is part of the user rather than a module of its own; `products` depends on `users::api` (the authenticated user), owns `products` and `product_variants`, and exposes `Products` (`count_owned`, `delete_all_owned`); `account` is a table-free process module using both for `GET /me/summary` and `DELETE /me`. `tests/architecture.rs` checks that only `api` is imported, there are no cycles, and each `sql/queries/<module>.sql` file uses only tables assigned to that module by `schema.sql`. See the inter-module section of the [structure guide](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/application-structure.md#between-modules).

Having the primary resource module write other modules' tables was rejected (account deletion in one SQL statement inside `users`): it provides atomicity, but spreads each resource's rules across other modules' SQL, and every new module enlarges the primary one. Instead, cross-module operations are not atomic and use idempotent steps in a safe order.

Do not modify the generic runtime to register another entity. If an application file grows, split its implementation within the same layer rather than adding another step to the flow.

## Backend contracts

- PostgreSQL 18 or later; new entities use database-generated UUIDv7 and UUID FKs. Do not convert existing identifiers without an agreed phased procedure. Use `Uuid` directly, without per-entity newtypes unless specifically needed.
- Parameterized SQL with Cornucopia; closed sort/filter selection. Queries provide per-operation projections; do not introduce an ORM or universal CRUD without an agreed requirements change. `wernyx-resource` (`../.wernyx/wernyx/crates/wernyx-resource`) is not an ORM: it was adopted for operations defined once for REST and MCP, and for the use cases of resources owned by the user (`wernyx_resource::crud::Crud`, its decision 0003): the products module implements one repository trait per operation with its own Cornucopia SQL, takes the owner as `Owner` (built only from the authenticated user), and binds it into cursors with `Scoped`. Repositories, SQL, and rules beyond ownership stay in each module; non-owned resources such as users keep hand-written use cases. The products CRUD was moved from five hand-written feature files to one `resource!` declaration: the generated operations keep their `operationId`s, paths, and texts, so the contract did not change. The request DTOs are not the domain types (`domain/` does not depend on `validator`, checked by `tests/architecture.rs`); `resource!` converts them with `From`.
- Input is normalized and validated at HTTP; use case conversions only move data. Use cases apply authorization, while SQL maintains isolation and integrity atomically.
- Creating, listing, and deleting products requires a loaded user; the client never supplies ownership. The relationship uses `ON DELETE RESTRICT`; violations from `DELETE /users/{id}` map to `409 user_in_use` through `wernyx::database::is_referenced`, because the FK belongs to `products` and `users` does not know its name (see referenced rows from another module in `wernyx::guides::errors`).
- Atomicity follows the [wernyx transaction guide](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/transactions.md). Account deletion (`DELETE /me`) belongs to the `account` process: it calls `Products::delete_all_owned`, then `Users::delete_user`, each atomic within its module. If it fails between steps, the user remains without products and retrying completes deletion; if a product is created between steps, the FK prevents deletion (`409 user_in_use`). Within `products`, `delete_all_owned` deletes the owner's variants and products in one statement (a data-modifying CTE; the variants' foreign key is `NO ACTION`, checked at the end of the statement). No application operation currently needs `database::transaction`.
- A variant has its own `user_id` and a composite foreign key `(product_id, user_id) → products (id, user_id)`, so its owner is its product's. Deleting a product with variants is refused by that key and answered `409 in_use` (`wernyx_resource::crud::InUse`); there is no cascade, so the API deletes only what the client names.
- Errors: `wernyx` uses `thiserror` for errors it owns (`wernyx::Error` at startup, `ConfigError`, `TransactionError`) and carries application technical errors, whose types it does not know, as `anyhow::Error`: repositories simply propagate them and the boundary returns `500`, or `503 service_unavailable` when PostgreSQL is unavailable. Client-visible outcomes are domain enums, not errors. Logs omit PostgreSQL `DETAIL`/`HINT`. See [wernyx errors](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/errors.md).
- Public user CRUD endpoints are examples, not a production-ready account management policy. The resolver can provision verified profiles without linking by email; see the local authentication note.

## Checks

The `justfile` groups checks: `just check` (formatting, clippy, tests), `just features` (each application feature), and `just test-postgres` (ignored tests against disposable PostgreSQL 18 in Docker). `wernyx` checks and `just release-check` live in the Wernyx repository (see versioning in `../.wernyx/wernyx/crates/wernyx/README.md`). Equivalent commands:

```sh
cargo fmt --all -- --check
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
TEST_DATABASE_URL='postgres://...' cargo test postgres_cursor -- --ignored
TEST_DATABASE_URL='postgres://...' cargo test postgres_products -- --ignored
TEST_DATABASE_URL='postgres://...' cargo test postgres_list_query_plans -- --ignored
TEST_DATABASE_URL='postgres://...' cargo test --test schema_tooling -- --ignored
```

`cargo test` includes `tests/architecture.rs`, which turns the mechanical rules in `AGENTS.md` into tests. If a rule changes by agreement, update the document and test together.

By project decision, modules remain outside the initial commit; do not discard them or add them to commits without instruction. Database tests require an isolated environment, not the real production database.

Application-specific policies for [nested resources](nested-resources.md), [local identity](authentication.md), [listings](pagination.md), and [agent evaluation](model-evaluation.md) remain alongside this application. Personal reflections and process narratives belong outside the code repository.
