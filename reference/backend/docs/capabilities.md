# Capability coverage

[← README](../README.md) · [Quick start](quickstart.md) · [Testing](development.md)

This repository is the integrated reference application for `wx-api`, not an exhaustive demonstration of every library API. It shows realistic features together; small or alternative setups belong in the [core examples](../../.wixet/wx-api/crates/wx-api/examples/), and generic contracts remain in the core guides.

## Reading the matrix

- **Implemented**: an application example and automated tests exist. This does not imply a deployed environment has been validated.
- **Partial**: configuration, instrumentation, or documentation exists, but an integrated example or external validation is missing.
- **Core only**: documented or tested in `wx-api`, without an application example here.
- PostgreSQL tests are ignored by default and require an explicit run against a disposable PostgreSQL 18 server. See [test commands and prerequisites](development.md#postgresql-and-schema-tests).

The test column identifies coverage to run, not a historical test report. `just check` and `just features` do not validate AWS deployment, real identity providers, or telemetry backends.

## Integrated application examples

| Capability | Example code | Guide | Tests / validation | Status |
|---|---|---|---|---|
| Typed startup components and router composition | [main](../src/main.rs), [bootstrap](../src/bootstrap/mod.rs) | [Configuration](configuration.md) | [Startup tests](../tests/auth_startup.rs), [architecture tests](../tests/architecture.rs) | Implemented |
| Module boundaries and transport-independent use cases | [User use cases](../src/modules/users/application/use_cases.rs), [module API](../src/modules/users/api.rs) | [Architecture](ai/engineering-decisions.md) | [Architecture tests](../tests/architecture.rs), [HTTP/use case tests](../src/modules/users/features/mod.rs) | Implemented |
| PostgreSQL persistence, UUIDv7, and generated queries | [Schema](../sql/schema/schema.sql), [user SQL](../sql/queries/users.sql), [adapter](../src/modules/users/infrastructure/postgres_repository.rs) | [Schema workflow](ai/database-schema.md) | [Schema tooling](../tests/schema_tooling.rs), [PostgreSQL user tests](../src/modules/users/infrastructure/postgres_repository_tests.rs); require PostgreSQL and schema tools | Implemented |
| HTTP input normalization and validation | [Create user](../src/modules/users/features/create_user.rs), [list users](../src/modules/users/features/list_users.rs) | [Using the API](api.md) | [User HTTP tests](../src/modules/users/features/mod.rs), [product HTTP tests](../src/modules/products/tests.rs) | Implemented |
| Business conflicts and HTTP error mapping | [Delete user](../src/modules/users/features/delete_user.rs), [user adapter](../src/modules/users/infrastructure/postgres_repository.rs) | [Routes and permissions](api.md#routes-and-permissions), [core errors](../../.wixet/wx-api/crates/wx-api/docs/errors.md) | [User HTTP tests](../src/modules/users/features/mod.rs), [product integration tests](../src/modules/product_integration_tests.rs), architecture checks | Implemented |
| OpenAPI and route security declarations | [User router](../src/modules/users/router.rs), [product router](../src/modules/products/router.rs) | [Using the API](api.md) | Router and HTTP tests check schemas and protected operations | Implemented |
| Signed keyset pagination, sorting, text filters, and hybrid search | [User pagination specification](../src/modules/users/domain/repository/pagination.rs), [SQL](../sql/queries/users.sql) | [Pagination](ai/pagination.md) | [User HTTP tests](../src/modules/users/features/mod.rs), [PostgreSQL cursor tests](../src/modules/users/infrastructure/postgres_repository_tests.rs), [query plan tests](../src/modules/query_plan_tests.rs) | Implemented |
| JWT authentication, local user resolution, and atomic first-access provisioning | [Resolver](../src/modules/users/infrastructure/postgres_repository.rs), [GET /me](../src/modules/users/features/me.rs) | [Local Better Auth setup](quickstart.md), [identity contract](ai/authentication.md) | [Startup tests](../tests/auth_startup.rs), [PostgreSQL identity/provisioning tests](../src/modules/users/infrastructure/postgres_repository_tests.rs); local recipe also manually exercised | Implemented |
| Owner-scoped products and nested collection authorization | [Product use cases](../src/modules/products/application/use_cases.rs), [adapter](../src/modules/products/infrastructure/postgres_repository.rs), [product variants (nested `resource!`)](../src/modules/products/features/variants.rs), [variants adapter](../src/modules/products/infrastructure/postgres_variant_repository.rs) | [Product examples](api.md#authenticated-users-products), [nested resources](ai/nested-resources.md) | [Product HTTP tests](../src/modules/products/tests.rs), [PostgreSQL integration tests](../src/modules/product_integration_tests.rs) | Implemented |
| Cross-module coordination with safe, retryable steps | [Account use cases](../src/modules/account/application/use_cases.rs) | [Account deletion](api.md#delete-the-account) | [Account tests](../src/modules/account/features/mod.rs), [PostgreSQL integration tests](../src/modules/product_integration_tests.rs) cover partial failure and retry | Implemented; deliberately not a cross-module transaction |
| OAuth-protected MCP with read and write tools, each defined once with its REST operation | [whoami (`GET /me`)](../src/modules/users/features/me.rs), [products CRUD declared once with `resource!`](../src/modules/products/features/mod.rs), [duplicate_product (custom operation)](../src/modules/products/features/duplicate_product.rs), [profile (singular `resource!`)](../src/modules/users/features/profile.rs), [variants (nested `resource!`)](../src/modules/products/features/variants.rs), [routes and tools composed from one state](../src/modules/products/router.rs), [bootstrap](../src/bootstrap/mod.rs) | [Local OAuth and Inspector](local-mcp.md), [operations guide](../../.wixet/wx-api/crates/wx-resource/docs/operations.md) | [user MCP tests](../src/modules/users/features/mod.rs), [product MCP tests](../src/modules/products/tests.rs), [tools contract](../contract/mcp-tools.json), [core protocol/security tests](../../.wixet/wx-api/crates/wx-api/tests/mcp.rs); local OAuth flow manually exercised with `whoami` | Implemented; fourteen tools |
| Business metric with conditional recording | [users.provisioned](../src/modules/users/infrastructure/metrics.rs), [resolver](../src/modules/users/infrastructure/postgres_repository.rs) | [Metrics](operations.md#logs-and-metrics) | [PostgreSQL provisioning tests](../src/modules/users/infrastructure/postgres_repository_tests.rs) use `TestMetrics` for recording/non-recording cases | Implemented |

## Runtime and operational coverage

These are capabilities the application can use, but compilation and unit tests alone do not prove external systems are configured correctly.

| Capability | Example / implementation | Guide | Tests / remaining validation | Status |
|---|---|---|---|---|
| Generic JWT and Cognito presets | [Application features](../Cargo.toml), [core Cognito example](../../.wixet/wx-api/crates/wx-api/examples/cognito.rs) | [Providers and runtimes](configuration.md#providers-and-runtimes), [core authentication](../../.wixet/wx-api/crates/wx-api/docs/authentication.md) | [Startup tests](../tests/auth_startup.rs) validate configuration; real issuer login/token flows are not demonstrated end to end here | Partial |
| HTTP health probes, request IDs, CORS, timeouts, and panic handling | [Core HTTP infrastructure](../../.wixet/wx-api/crates/wx-api/src/http.rs), [application composition](../src/bootstrap/mod.rs) | [Configuration](configuration.md), [core configuration](../../.wixet/wx-api/crates/wx-api/docs/configuration.md) | Core tests own middleware behavior; no separate application walkthrough for each middleware | Partial: reused from core |
| PostgreSQL TLS and pool configuration | [Declared database component](../src/main.rs) | [PostgreSQL configuration](configuration.md#postgresql-connection-and-schema) | Core owns TLS policy tests; quick start uses local plaintext PostgreSQL, not a certificate-backed server | Partial |
| Repository tracing and W3C propagation | [User spans](../src/modules/users/infrastructure/postgres_repository.rs), [product spans](../src/modules/products/infrastructure/postgres_repository.rs), [core observability](../../.wixet/wx-api/crates/wx-api/src/observability.rs) | [Core traces](../../.wixet/wx-api/crates/wx-api/docs/traces.md) | [User PostgreSQL tests](../src/modules/users/infrastructure/postgres_repository_tests.rs) inspect spans and sensitive-data exclusion; no local collector/viewer recipe here | Partial: instrumentation present, exported trace walkthrough missing |
| OTLP metrics and traces | [otel feature](../Cargo.toml), [business instruments](../src/modules/users/infrastructure/metrics.rs) | [OTLP metrics recipe](operations.md#opentelemetry-with-otlp), [core traces](../../.wixet/wx-api/crates/wx-api/docs/traces.md) | [Startup tests](../tests/auth_startup.rs) and core telemetry tests; no automated application-to-backend export test here | Partial |
| HTTP and Lambda runtimes | [Runtime feature](../Cargo.toml), [main](../src/main.rs) | [Lambda build and local invocation](operations.md#aws-http-api-gateway-and-lambda) | [Startup tests](../tests/auth_startup.rs) check detection/selection; a real AWS deployment has not been validated | Partial |
| CloudWatch EMF and per-invocation telemetry export | [Core telemetry](../../.wixet/wx-api/crates/wx-api/src/telemetry.rs) | [Lambda metrics](operations.md#lambda-metrics-and-local-testing), [core export guide](../../.wixet/wx-api/crates/wx-api/docs/metrics-export.md) | Core tests cover exporter behavior; CloudWatch ingestion and dashboards have not been validated for this application | Partial |

## Capabilities without an application example

| Capability | Canonical reference | Existing evidence / missing example | Status |
|---|---|---|---|
| Multi-statement transactions, isolation, retries, and rollback | [Core transactions](../../.wixet/wx-api/crates/wx-api/docs/transactions.md), [PostgreSQL transaction tests](../../.wixet/wx-api/crates/wx-api/tests/postgres_transaction.rs) | No application operation currently needs `database::transaction`; account deletion is not an example of one | Core only |
| Optional identity with `OptionalUser` | [Core authentication](../../.wixet/wx-api/crates/wx-api/docs/authentication.md), [extractors](../../.wixet/wx-api/crates/wx-api/src/auth/mod.rs) | No application route demonstrates authenticated and anonymous behavior in the same handler | Core only |
| Custom authentication providers | [Core provider guide](../../.wixet/wx-api/crates/wx-api/docs/authentication.md#custom-provider) | Application uses configured JWT providers, not a custom `AuthenticationProvider` | Core only |
| Programmatic configuration and custom tracing layers | [Core components](../../.wixet/wx-api/crates/wx-api/docs/components.md) | No application setup uses `database_with`, `cursors_with`, or `Components::tracing_layer` | Core only |
| Smaller component combinations | [Minimal core example](../../.wixet/wx-api/crates/wx-api/examples/minimal.rs) | Main application deliberately enables database, cursors, authentication, and MCP together; minimal example's resolver rejects identities until replaced | Core example only |

## Keeping this reference useful

1. When adding a capability to `wx-api`, decide whether it needs an integrated example here or a small example in the core repository. Do not invent application features just to populate the matrix.
2. Link code, a guide, and relevant tests. Distinguish configuration tests from end-to-end behavior and external deployment validation.
3. Keep provider/runtime alternatives in the matrix even when the main quick start uses Better Auth over HTTP.
4. Update coverage when an example or validation is added or removed. Do not describe planned tools such as `search_products` as implemented.
5. Follow the [core repository's contribution rules](../../.wixet/wx-api/AGENTS.md) for any work there; this matrix does not authorize changes to that repository.

Useful next gaps to close are a local OTLP trace-viewing recipe and focused core examples for optional identity and programmatic configuration. Real Cognito/AWS/CloudWatch validation should be recorded separately when it is actually performed.
