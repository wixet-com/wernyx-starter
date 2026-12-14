# Backend

The application's Rust backend, started from the wernyx-starter template, on [`wx-api`](https://github.com/wixet-com/wernyx) and [`wx-resource`](https://github.com/wixet-com/wernyx) (crates of the Wernyx workspace): PostgreSQL 18 with type-safe Cornucopia queries, OpenAPI, signed cursor pagination and an OAuth-protected MCP server. It contains only what every application needs, with its tests:

- **Identity**: the local user, provisioned on first access from a verified JWT (`GET /me`, MCP tool `whoami`).
- **Account**: `DELETE /me`, which deletes the user's data module by module, then the user.
- **Notes**: one resource owned by the user (`/notes`, five REST operations and five MCP tools), declared once with `wx_resource::resource!`. It is the example to copy for your own resources.

**[Start a new application →](../.wixet/wernyx-starter/docs/new-application.md)**: `./new-app <name>` from the wernyx-starter root, then add your resources. For the patterns not shown here (custom operations, nested and singular resources, public routes, search), see the reference application (`.wixet/wernyx-starter/reference/backend`).

## Run it

**[Quick start →](docs/quickstart.md)**: PostgreSQL in Docker, the schema, a local Better Auth, and the API with a user account.

Once the application has its frontend entry point (`frontend/src/main.ts`), `./dev up` from the application root starts PostgreSQL, a local Better Auth, the API and the frontend in Docker Compose. To run the API natively you need Rust/Cargo (edition 2024), Docker, Git, OpenSSL and `pg-schema-diff`, and `./dev prepare` once to fetch `wx-api` and `wx-resource` into `.wixet/wx-api` at the commit pinned in `tooling/dependencies.lock`.

> The API needs a reachable JWT/JWKS issuer to start. The quick start includes a local one.

## Guides

| I want to… | Guide |
|---|---|
| Create my own application from this one | [New application](../.wixet/wernyx-starter/docs/new-application.md) |
| Set up a local environment from scratch | [Quick start](docs/quickstart.md) |
| Connect and authorize an MCP client | [Local OAuth and MCP Inspector](docs/local-mcp.md) |
| Find routes, permissions, and examples | [Using the API](docs/api.md) |
| Change environment variables, providers, or PostgreSQL connections | [Configuration](docs/configuration.md) |
| Deploy to Lambda or export metrics | [Deployment and observability](docs/operations.md) |
| Run tests or troubleshoot a failure | [Testing and troubleshooting](docs/development.md) |

## Development

```sh
just check          # formatting, clippy, and tests
just features       # check each feature (requires cargo-hack)
just test-postgres  # tests with a disposable PostgreSQL 18 Docker container
```

Architecture: handler → use case → repository, with `domain/`, `application/`, `infrastructure/`, and `features/` modules. `wx-api` provides shared infrastructure, `wx-resource` the CRUD conventions; this application owns its entities, SQL, and composition in `bootstrap::build_app`.

- [Application architecture](docs/ai/engineering-decisions.md), [authentication](docs/ai/authentication.md), [pagination](docs/ai/pagination.md), and [declarative schema, without migrations](docs/ai/database-schema.md).
- [wx-api core guides](../.wixet/wx-api/crates/wx-api/README.md) (also in `wx_api::guides` in rustdoc) and [wx-resource guides](../.wixet/wx-api/crates/wx-resource/README.md) (`wx_resource::guides`).
- [Project rules](AGENTS.md) and [contributing and authorship](../CONTRIBUTING.md) (at the repository root, with the CI workflow and the authorship hook: `git config core.hooksPath .githooks` once per clone).

## License

Licensed under the [MIT license](../LICENSE).

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this work by you shall be licensed as above, without any additional terms or conditions.
