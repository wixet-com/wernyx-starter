# Application configuration

[← README](../README.md) · [Quick start](quickstart.md) · [Deployment](operations.md)

## Providers and runtimes

| Issuer / execution | Compilation feature | `AUTH_PROVIDER` |
|---|---|---|
| Better Auth, local HTTP | `auth-better-auth-jwt` | `better-auth-jwt` |
| Amazon Cognito, HTTP or Lambda | `auth-cognito` | `cognito` |
| Another OIDC issuer, HTTP or Lambda | `auth-jwt` | `jwt` |
| AWS HTTP API Gateway → Lambda | `runtime-lambda` + issuer feature | Issuer's provider |

Both are required: the feature includes the provider and `AUTH_PROVIDER` selects its configuration at startup. There is no default provider; `cargo run` without an authentication feature is not enough.

The runtime is selected with `WERNYX_RUNTIME=http|lambda` or, if unset, by detecting `AWS_LAMBDA_RUNTIME_API`. The API always verifies JWTs through JWKS, including on Lambda: API Gateway has no JWT authorizer.

## Environment variables

`src/main.rs` declares `Components::new().database().cursors().auth().mcp()`. `wernyx::run` validates the environment and supplies resources to `bootstrap::build_app`, which wires repositories, the resolver, routers, OpenAPI, and tools. Neither `main` nor bootstrap reads variables directly; the exception is Sentry, an application integration that the Sentry client configures from its own variables.

| Declaration | Variables |
|---|---|
| `.database()` | `DATABASE_URL`; optional `DATABASE_POOL_MAX_SIZE` (default 20, 2 on Lambda) and `DATABASE_POOL_TIMEOUT_SECONDS` (5) |
| `.cursors()` | `CURSOR_HMAC_KEY` |
| `.auth()` | `AUTH_PROVIDER` and the selected provider's variables |
| `.mcp()` | `MCP_RESOURCE_URL`, the exact public `/mcp` URL, different from `AUTH_AUDIENCE` |
| Always | `LOG_FORMAT`, `RUST_LOG`, `WERNYX_RUNTIME`, `PORT`, `REQUEST_TIMEOUT_SECONDS`, `CORS_ALLOWED_ORIGINS`, `OTEL_*` |
| Application (`bootstrap::sentry`) | Optional `SENTRY_DSN` (without it, nothing is sent to Sentry), `SENTRY_ENVIRONMENT` and `SENTRY_RELEASE` (default `wernyx-app-template@<version>`); see "Errors to Sentry" in [operations](operations.md) |

**`.env` is not loaded automatically.** Export variables or inject them through your execution tool. All options and limits are in the [core configuration guide](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/configuration.md).

## PostgreSQL connection and schema

PostgreSQL **18 or later** is required; primary keys use `uuidv7()`. For a remote server that requires encryption:

```sh
export DATABASE_URL='postgres://user:password@server.example/database?sslmode=require'
```

Without `sslmode`, there is no TLS; `require` validates the certificate and hostname without falling back to plaintext. See [PostgreSQL and TLS](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/configuration.md#postgresql-and-tls). Keep credentials out of Git and shared logs.

The schema is declarative and **there are no migrations**. The [quick start](quickstart.md#3-configure-and-apply-the-schema) prepares a local database. For later changes, follow the full [schema, hazards, and existing-data workflow](ai/database-schema.md); do not apply unreviewed plans.

`CURSOR_HMAC_KEY` must contain 32 random bytes in standard Base64 (`openssl rand -base64 32`). Keep it across restarts and share it between replicas; changing it invalidates cursors. It is not an authentication token or the Better Auth secret. See [Application pagination](ai/pagination.md).

## Use an existing Better Auth service

The JWT plugin must publish `/api/auth/jwks`, use **EdDSA/Ed25519**, explicit issuer/audience values, and a stable `sub`. Valid `name` and `email` claims allow initial local provisioning. The [quick start](quickstart.md#5-start-the-api) provides variables and the startup command; adjust values to match your issuer.

Common options, before `cargo run`:

```sh
export AUTH_JWKS_CACHE_SECONDS=300
export AUTH_HTTP_TIMEOUT_SECONDS=5
export LOG_FORMAT=text
# Only for a frontend on another origin; unset means no CORS headers.
export CORS_ALLOWED_ORIGINS='http://localhost:5173'
```

For another port, change both `PORT` **and** the public `MCP_RESOURCE_URL`. With OAuth, also update the resource in Better Auth and the client. Do not configure CORS in both the gateway and the application.

## Configuration from code

For secrets loaded at startup from SSM, Secrets Manager, or Vault, use `database_with` / `cursors_with` in `main`, without `std::env::set_var` or bootstrap changes. Unspecified values use library defaults, not environment values. For a custom provider, construct `AuthService` in `build_app` without declaring `.auth()`.

Canonical recipes are in [Components](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/components.md) and [Authentication](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/authentication.md); generic implementations are not duplicated here.
