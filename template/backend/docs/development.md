# Testing and troubleshooting

[← README](../README.md) · [Quick start](quickstart.md) · [Configuration](configuration.md)

Run commands from the backend directory (the one with `Cargo.toml`). Run `./dev prepare` once from the root first: it fetches `wernyx` and `wernyx-resource` (crates of the Wernyx workspace, at the commit pinned in `tooling/dependencies.lock`) into `.wernyx/wernyx`, so they are at `../.wernyx/wernyx/crates/wernyx` and `../.wernyx/wernyx/crates/wernyx-resource` from here. Once the application has its frontend, `./dev verify` from the application root runs the full verification on a fresh PostgreSQL. Add `--docker` to run the checks in the workspace container.

## Routine checks

The `justfile` groups checks (requires [just](https://github.com/casey/just); run `just` without arguments to list them):

```sh
just check          # formatting, clippy with and without features, tests
just features       # clippy for each feature (requires cargo-hack)
just msrv           # tests with the rust-version toolchain
just test-postgres  # ignored tests with disposable PostgreSQL 18 in Docker
just deny           # dependency advisories and licenses (requires cargo-deny)
```

Install cargo-hack with `cargo install --locked cargo-hack`. If the quick start PostgreSQL is running on 55418, use `just test-postgres 55419` to avoid a conflict.

Library checks (feature combinations, MSRV, rustdoc, cargo-semver-checks, CHANGELOG, and `just release-check`) run in the Wernyx repository, not here.

CI lives at the repository root. In wernyx-starter, its CI (`.github/workflows/ci.yml`) runs the template checks and `./dev reference verify --docker`; a generated application's workflow (`.github/workflows/verify.yml`) runs `./dev verify --docker`.

Individual commands:

```sh
cargo test
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
# Core rustdoc, including its guides:
cargo doc -p wernyx --all-features --no-deps --open
```

## PostgreSQL and schema tests

With a local or disposable server and `DATABASE_URL` exported:

```sh
TEST_DATABASE_URL="$DATABASE_URL" cargo test postgres_users -- --ignored
TEST_DATABASE_URL="$DATABASE_URL" cargo test postgres_notes -- --ignored
TEST_DATABASE_URL="$DATABASE_URL" cargo test postgres_list_query_plans -- --ignored
TEST_DATABASE_URL="$DATABASE_URL" cargo test postgres_column_limits -- --ignored
# Requires pg-schema-diff and cornucopia (or PG_SCHEMA_DIFF / CORNUCOPIA paths):
TEST_DATABASE_URL="$DATABASE_URL" cargo test --test schema_tooling -- --ignored
```

- `tests/architecture.rs`, included in `cargo test`, enforces `AGENTS.md`: layers, `api.rs` interfaces, no cycles, table ownership, conflicts, metrics, schema, and SQL. Fix failures according to the referenced guide rather than bypassing the test.
- PostgreSQL tests use temporary schemas; do not run them against production.
- `schema_tooling` creates and drops its own database: it needs those permissions and a disposable server. It checks schema convergence (an empty subsequent plan with no hazards) and that Cornucopia matches `crates/database`.
- `postgres_users` tests identity lookup, first-access provisioning (with its spans and the `users.provisioned` metric), and user deletion.
- `postgres_notes` tests owner isolation and pagination through HTTP, the owned-resource contract of `wernyx_resource::testing::OwnedResource` over the PostgreSQL repository, and account deletion with real modules: a note created between steps (`409 user_in_use`), failure to delete the user, and a retry that completes deletion.
- `postgres_list_query_plans` checks generic listing plans: index-backed cursor continuation, without sorts or full scans.
- `postgres_column_limits` checks that the length limits of the request bodies in `contract/openapi.json` match the `VARCHAR` columns that store them.

## Common problems

| Problem | What to check |
|---|---|
| Provider requires a compilation feature | The feature matching `AUTH_PROVIDER` |
| JWKS error at startup | Reachable issuer, correct URL, OKP/Ed25519 keys, and required configuration |
| `401` on `/me` | Valid plugin JWT: signature, issuer, audience, and expiration; not the session cookie |
| `403` on `/me` | New identity missing valid `name` and `email` claims for provisioning |
| `503` during authentication | Keys could not be refreshed; check JWKS and connectivity |
| `401` on Lambda | Same causes; also check that API Gateway has no JWT authorizer |
| Port in use | Change the port and related URLs, or stop the relevant process |
| `503 request_timeout` | Handler exceeded `REQUEST_TIMEOUT_SECONDS`; look up `x-request-id` in logs |
| `/health/ready` returns `503` | PostgreSQL did not respond within 2 s; the `WARN` event explains why |
| Better Auth TypeScript error after copying | No backslashes before `;`, `]`, or parentheses |
| `401` or `403` on MCP | See [OAuth/MCP troubleshooting](local-mcp.md#troubleshooting) |

To locate a `500`, start with `RUST_LIB_BACKTRACE=1`; technical error details are not exposed to clients. Do not share credentials, tokens, or personal data when troubleshooting. Error codes are stable identifiers; messages are not.

## Development references

- [Application architecture](ai/engineering-decisions.md): module structure and composition.
- [Authentication](ai/authentication.md) and [pagination](ai/pagination.md).
- [Declarative schema](ai/database-schema.md): regenerate Cornucopia, review the plan, and authorize only agreed hazards.
- [Canonical core guides](../../.wernyx/wernyx/crates/wernyx/README.md): generic contracts, components, transactions, errors, metrics, and MCP.
- [Project rules](../AGENTS.md) and [contributing](../../CONTRIBUTING.md) (at the repository root).
- The reference application, [`.wernyx/wernyx-starter/reference/backend`](../../.wernyx/wernyx-starter/reference/backend/docs/capabilities.md): nested resources, custom operations, hybrid search, and a model evaluation task.
