# Reference backend

The backend of wernyx-starter's reference application (package `wernyx-reference`), showing every pattern of `wernyx` and `wernyx-resource` with its tests; its frontend is the [reference frontend](../frontend). A Rust API with PostgreSQL 18, type-safe Cornucopia queries, OpenAPI, and signed cursor pagination. Includes users, user-owned products, and an OAuth-protected MCP server.

## Get started

**[Quick start →](docs/quickstart.md)** — copy-and-paste commands to run PostgreSQL in Docker, apply the schema, set up local Better Auth, and try the API with a user account.

Run `./dev reference up` from the wernyx-starter root to start the API and frontend on the host, with PostgreSQL and a local Better Auth in Docker. Add `--docker` to run the full stack in containers. `./dev reference verify` runs the full checks and the Playwright suite. To run the API natively you need Rust/Cargo (edition 2024), Docker, Git, OpenSSL, and `pg-schema-diff`, and `./dev prepare` once from the wernyx-starter root to fetch `wernyx` and `wernyx-resource` into `.wernyx/wernyx` at the commit pinned in `tooling/dependencies.lock`. The guide covers setup and the additional Better Auth requirements.

> The API needs a reachable JWT/JWKS issuer to start. The quick start includes a local one. The public user CRUD endpoints are demonstrations: do not deploy them without deciding on an access policy.

## Guides

| I want to… | Guide |
|---|---|
| Set up a local environment from scratch | [Quick start](docs/quickstart.md) |
| Connect and authorize an MCP client | [Local OAuth and MCP Inspector](docs/local-mcp.md) |
| Find routes, permissions, and product examples | [Using the API](docs/api.md) |
| Change environment variables, providers, or PostgreSQL connections | [Configuration](docs/configuration.md) |
| Deploy to Lambda or export metrics | [Deployment and observability](docs/operations.md) |
| Run tests or troubleshoot a failure | [Testing and troubleshooting](docs/development.md) |
| Check which capabilities have examples and tests | [Capability coverage](docs/capabilities.md) |

## Development

```sh
just check          # formatting, clippy, and tests
just features       # check each feature (requires cargo-hack)
just test-postgres  # tests with a disposable PostgreSQL 18 Docker container
```

Architecture: handler → use case → repository, with `domain/`, `application/`, `infrastructure/`, and `features/` modules. `wernyx` provides shared infrastructure, `wernyx-resource` the CRUD conventions; this application owns its entities, SQL, and composition in `bootstrap::build_app`.

- [Application architecture](docs/ai/engineering-decisions.md) and [nested resources](docs/ai/nested-resources.md).
- [Authentication](docs/ai/authentication.md), [pagination](docs/ai/pagination.md), and [declarative schema, without migrations](docs/ai/database-schema.md).
- [wernyx core guides](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/README.md) (also available in `wernyx::guides` in rustdoc) and [wernyx-resource guides](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx-resource/README.md) (`wernyx_resource::guides`).
- [Project rules](AGENTS.md), [contributing and authorship](../../CONTRIBUTING.md) (at the wernyx-starter root, with the CI workflow and the authorship hook: `git config core.hooksPath .githooks` once per clone), and [model evaluation](docs/ai/model-evaluation.md).

## License

Licensed under the [MIT license](../../LICENSE).

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this work by you shall be licensed as above, without any additional terms or conditions.
