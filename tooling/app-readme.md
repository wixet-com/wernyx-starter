## Run locally

Run `./dev doctor`, then `./dev up`. The runner fetches the starter and any Angular revisions from `tooling/dependencies.lock`. Cargo fetches the Wernyx libraries from the revision declared in `backend/Cargo.toml` and recorded in `backend/Cargo.lock`. The application profile is stored in `.wernyx-profile`. Set `WERNYX_APP_DOCKER`, `WERNYX_APP_POSTGRES` or `WERNYX_APP_AUTH` to `1` there to opt into each component.

- **External PostgreSQL**. Export `DATABASE_URL` for your development database and provision it from `backend/sql/schema/schema.sql`. The runner applies the schema automatically only to its own PostgreSQL.
- **External identity**. Export `AUTH_PROVIDER` and the variables for that provider. For Better Auth, set `AUTH_PROVIDER=better-auth-jwt`, `AUTH_ISSUER`, `AUTH_AUDIENCE` and `AUTH_JWKS_URL`. See the [provider configuration](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/configuration.md#jwt-verifier). For MCP, the provider must issue MCP OAuth tokens for the printed resource URL, or for the canonical `MCP_RESOURCE_URL` you supply.
- **Local fixtures**. The opted-in application PostgreSQL and Better Auth run in Docker with separate persistent volumes. With local Better Auth, `./dev token` prints a development token. The frontend proxy uses `AUTH_URL` when you configure an external Better Auth service. <!-- frontend-only -->
- **Local fixtures**. The opted-in application PostgreSQL and Better Auth run in Docker with separate persistent volumes. With local Better Auth, `./dev token` prints a development token. <!-- api-only -->

Use `./dev up --docker` or `./dev up --native` to override the selected toolchain for one run. External services used from Docker must be reachable from the workspace container. `./dev status`, `./dev logs` and `./dev down` manage the running stack. With local fixtures, `./dev clean data|auth|all` deletes the selected local volumes.

## Verify and regenerate

`./dev verify` runs the Rust formatting, lint and unit tests on the host. Use `./dev verify --fixtures` for the full integration suite on disposable PostgreSQL and Better Auth instances, and add `--docker` to run the toolchain in Docker. CI uses that full suite. `./dev schema` and `./dev generate` use a disposable PostgreSQL by default. To generate against an already provisioned development database, set `WERNYX_SCHEMA_DATABASE_URL`. In that mode the runner reads the schema without applying DDL.<!-- frontend --> Full verification includes the Angular build and browser tests.<!-- /frontend --><!-- openspec --> Verification validates OpenSpec documents when present.<!-- /openspec -->

Read the [application guide](.wernyx/wernyx-starter/docs/new-application.md) after `./dev prepare`.
