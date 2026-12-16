# Testing and troubleshooting

[← README](../README.md) · [Quick start](quickstart.md) · [Configuration](configuration.md)

Run commands from `reference/backend`. Run `./dev prepare` once from the wernyx-starter root first: it fetches `wernyx` and `wernyx-resource` (crates of the Wernyx workspace, at the commit pinned in `tooling/dependencies.lock`) into `.wernyx/wernyx`, so they are at `../.wernyx/wernyx/crates/wernyx` and `../.wernyx/wernyx/crates/wernyx-resource` from here. `./dev reference verify` runs the full checks plus the reference frontend's Playwright suite on a fresh PostgreSQL. Pass `--docker` to use the containerized toolchain.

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

CI lives at the wernyx-starter root: its workflow (`.github/workflows/ci.yml`) runs the template checks, `just check`, `just features`, `just msrv`, `just deny` and the PostgreSQL tests on this backend, `pnpm check` on the reference frontend, and `./dev reference verify --docker`.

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
TEST_DATABASE_URL="$DATABASE_URL" cargo test postgres_cursor -- --ignored
TEST_DATABASE_URL="$DATABASE_URL" cargo test postgres_products -- --ignored
TEST_DATABASE_URL="$DATABASE_URL" cargo test postgres_list_query_plans -- --ignored
# Requires pg-schema-diff and cornucopia (or PG_SCHEMA_DIFF / CORNUCOPIA paths):
TEST_DATABASE_URL="$DATABASE_URL" cargo test --test schema_tooling -- --ignored
```

- `tests/architecture.rs`, included in `cargo test`, enforces `AGENTS.md`: layers, `api.rs` interfaces, no cycles, table ownership, conflicts, metrics, schema, and SQL. Fix failures according to the referenced guide rather than bypassing the test.
- PostgreSQL tests use temporary schemas; do not run them against production.
- `schema_tooling` creates and drops its own database: it needs those permissions and a disposable server. It checks schema convergence (an empty subsequent plan with no hazards) and that Cornucopia matches `crates/database`.
- `postgres_products` tests account deletion with real modules: a product created between steps (`409 user_in_use`), failure to delete the user, and a retry that completes deletion.
- `postgres_list_query_plans` checks generic listing plans: index-backed cursor continuation, without sorts or full scans.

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
- [Nested resources](ai/nested-resources.md), [authentication](ai/authentication.md), and [pagination](ai/pagination.md).
- [Declarative schema](ai/database-schema.md): regenerate Cornucopia, review the plan, and authorize only agreed hazards.
- [Canonical core guides](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/README.md): generic contracts, components, transactions, errors, metrics, and MCP.
- [Project rules](../AGENTS.md), [contributing](../../../CONTRIBUTING.md) (at the wernyx-starter root), and [model evaluation](ai/model-evaluation.md).
