# Axum example API (wx-api)

A Rust API with PostgreSQL 18, type-safe Cornucopia queries, OpenAPI, and signed cursor pagination. Includes users, user-owned products, and an OAuth-protected MCP server.

## Get started

**[Quick start →](docs/quickstart.md)** — copy-and-paste commands to run PostgreSQL in Docker, apply the schema, set up local Better Auth, and try the API with a user account.

You need Rust/Cargo (edition 2024), Docker, Git, OpenSSL, and `pg-schema-diff`. Clone the `wx-api` library next to this repository, at `../wx-api`. The guide covers setup and the additional Better Auth requirements.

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

Architecture: handler → use case → repository, with `domain/`, `application/`, `infrastructure/`, and `features/` modules. `wx-api` provides shared infrastructure; this application owns its entities, SQL, and composition in `bootstrap::build_app`.

- [Application architecture](docs/ai/engineering-decisions.md) and [nested resources](docs/ai/nested-resources.md).
- [Authentication](docs/ai/authentication.md), [pagination](docs/ai/pagination.md), and [declarative schema, without migrations](docs/ai/database-schema.md).
- [wx-api core guides](../wx-api/README.md) (also available in `wx_api::guides` in rustdoc).
- [Project rules](AGENTS.md), [contributing and authorship](CONTRIBUTING.md), and [model evaluation](docs/ai/model-evaluation.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
