# Application authentication

## Canonical core references

Identity contracts, extractors, providers, JWKS caching, and AWS security are documented in the [wernyx authentication guide](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/authentication.md). Variables and features are in its [configuration guide](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/configuration.md). Both ship with the crate and appear in rustdoc; do not duplicate generic implementations or contracts here.

This note describes only this backend's resolver and routes.

## Composition and routes

`main` declares `.auth()` in `Components`. `bootstrap::build_app` constructs `PostgresUserRepository`, supplies it to `resources.auth_service(...)`, and passes the resulting `AuthService<AppUser>` to each module's `router::endpoints`, which stores it in its state (`UsersState`, `ProductsState`, which derive `wernyx::FromRef`). The resolver is in `src/modules/users/infrastructure/postgres_repository.rs`; it implements `wernyx::auth::UserResolver` using the local `AppUser` model from `users/domain/model.rs`.

- `GET /me`: protected; returns the loaded local user.
- `GET`/`PATCH /me/profile`: protected; the user's profile, keyed by the user alone (no id in the request). It is created in the same statement as the user, also by first-access provisioning; a user without one gets `404`.
- `DELETE /me` (`account` module): protected; deletes the authenticated account and all its products, with their variants, in two steps that can be retried after partial failure. The UUID comes from the loaded user. Returns `404` if concurrent deletion already removed it.
- `GET /products`, `POST /products`, `GET`/`PATCH`/`DELETE /products/{id}`, `POST /products/{id}/duplicate`: protected and restricted to the authenticated owner.
- `GET /users/{id}/products`: protected alias of the own-products listing. The use case requires the parent to match the authenticated user or returns a result translated to `404`. It reuses the listing use case and cursor context.
- Existing `/users` CRUD endpoints remain public demonstrations, not a production account management policy.

Handlers convert identity/DTOs into use case inputs; they do not pass `CurrentUser` or `ApiError` to the application layer. The SQL owner always comes from the loaded local UUID, never the body/query. Missing and other users' products return the same `404`. The core does not impose this authorization: the products module implements it.

## MCP

`main` declares `.mcp()` after `.auth()`, and `build_app` passes the same `PostgresUserRepository` resolver to `resources.mcp(...)`, with the tools of the modules' endpoints (`users::router::endpoints`, `profile_endpoints`, `products::router::endpoints`, `variant_endpoints`), which bootstrap merges with their routes: each module builds its routes and tools from one state. The server is mounted with `Application::with_mcp`. `wernyx` handles all authorization (OAuth challenge, `MCP_RESOURCE_URL` audience, `mcp:read` scope and `mcp:write` for write tools, `Host`/`Origin`, local user); see [`wernyx::guides::mcp`](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/mcp.md).

- `whoami` tool: the same `#[wernyx_resource::operation]` as `GET /me` (`users/features/me.rs`), with `mcp(name = "whoami")`. No arguments.
- `get_profile` (read, no arguments) and `update_profile` (idempotent write, input `{"bio"?, "language"?}`): the operations of `GET`/`PATCH /me/profile`, from the `singular` `resource!` in `users/features/profile.rs`.
- `list_products` and `get_product` (read), `create_product` and `duplicate_product` (additive writes), `update_product` (idempotent write, input `{"id": …, "changes": {…}}`), and `delete_product` (destructive, idempotent write): the operations of `GET /products`, `GET /products/{id}`, `POST /products`, `POST /products/{id}/duplicate`, `PATCH /products/{id}`, and `DELETE /products/{id}`, restricted to the token's user by the same use cases and SQL. `delete_product` answers `in_use` for a product with variants.
- `list_variants` and `get_variant` (read), `create_variant` (additive write, input `{"product_id": …, "variant": {…}}`), `update_variant` (idempotent write) and `delete_variant` (destructive write): the operations of `GET`/`POST /products/{product_id}/variants` and `GET`/`PATCH`/`DELETE /variants/{id}`; another user's product is `not_found`.
- Better Auth must also act as an OAuth server (`oauthProvider`, `jwt` with `issuer` matching `AUTH_ISSUER`, `cimd`, `MCP_RESOURCE_URL` in `resources`, scopes `mcp:read` and `mcp:write`, and `name`/`email` in the access token for provisioning). The recipe is in the core guide. The [local MCP recipe](../local-mcp.md) uses open dynamic registration instead of CIMD, for development only.
- Tests in `users/features/mod.rs` and `products/tests.rs` use `wernyx::mcp::testing::McpTestClient` with a mock repository.

## Resolver, provisioning, and lifecycle

The schema defines email, issuer/subject, and their unique constraint. Rows without issuer/subject remain unlinked, and the public CRUD cannot assign external identities.

The resolver looks up the exact issuer/subject pair. If it exists, it loads the user without overwriting the profile. Otherwise, a verified identity with a complete valid profile creates a local user: `name → first_name`, `last_name = ''`, normalized email, and a PostgreSQL-generated UUIDv7. It does not link by email or copy roles. Profile validation happens in the core provider and is not repeated in persistence. With `AUTH_PROVIDER=cognito` and access tokens, Cognito does not send `name` or `email` unless a *pre token generation* trigger adds them: existing linked accounts work without them, but new ones receive `403`.

The parameterized insert and issuer/subject upsert make provisioning atomic: concurrent access obtains the winning UUID without overwriting names or email. A new identity without enough profile data is not provisioned; an existing link can be loaded without providing a profile again.

Deleting the local user does not revoke the external identity. A valid token with enough profile data could recreate an empty account; the application must define blocking, permanent deletion, or synchronization if needed. Without profile claims, the deleted identity has no local user (`403`). The product FK uses `ON DELETE RESTRICT` to prevent cascading deletion through the public CRUD: `DELETE /users/{id}` returns `409 user_in_use` if products exist, and only `DELETE /me` (`account` process) deletes the account and products. Each automatic provisioning increments `users.provisioned`; the statement losing a provisioning race does not count (`inserted = false`).

## Deployment and specific tests

On Lambda, the API verifies tokens with the same provider as locally (`runtime-lambda,auth-better-auth-jwt`); API Gateway has no JWT authorizer, and `CurrentUser` protects the routes listed above. Follow the core deployment requirements (IAM, JWKS egress, request limits). A real AWS deployment has not been verified.

```sh
cargo test --all-features
TEST_DATABASE_URL='postgres://...' cargo test postgres_cursor -- --ignored
TEST_DATABASE_URL='postgres://...' cargo test postgres_products -- --ignored
```

Module PostgreSQL tests create isolated schemas and require PostgreSQL 18 with `CREATE SCHEMA` permission. Do not use production. Startup tests check configuration and provider selection; JWT tests belong to `wernyx`.
