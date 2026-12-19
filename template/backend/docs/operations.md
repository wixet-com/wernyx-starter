# Deployment and observability

[← README](../README.md) · [Configuration](configuration.md) · [Troubleshooting](development.md#common-problems)

## AWS HTTP API Gateway and Lambda

The application does not open an HTTP port on Lambda: it handles invocations when `AWS_LAMBDA_RUNTIME_API` is detected. The API verifies JWTs just as it does locally; API Gateway only forwards requests, **without a JWT authorizer**. See [Runtime](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/configuration.md#runtime).

### Build and package

With [Cargo Lambda](https://www.cargo-lambda.info/), for an ARM64 function:

```sh
cargo lambda build --release --arm64 --output-format zip \
  --no-default-features --features runtime-lambda,auth-better-auth-jwt
```

For Cognito, replace `auth-better-auth-jwt` with `auth-cognito`. Build for the function's operating system and architecture, not the development machine. Use a compatible custom runtime such as `provided.al2023`; the package must contain `bootstrap`.

**This repository does not create the function, API Gateway, IAM, or PostgreSQL connectivity.** A real AWS deployment of this application has not been validated.

### AWS configuration

- Set the same variables as locally **on the function**, not just in the build terminal: database, HMAC key, provider, issuer, and public MCP URL. See [Configuration](configuration.md).
- Do not configure a JWT authorizer in API Gateway; restrict Lambda invocation through IAM to the correct API/account.
- Allow outbound access to PostgreSQL and the issuer's JWKS; explicitly enable TLS where required.
- Limit requests at the gateway. If it handles CORS, do not set `CORS_ALLOWED_ORIGINS` in the API.
- Protect routes with `CurrentUser`; the gateway does not replace this authorization.

Full requirements are in [Authentication on Lambda](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/authentication.md#aws-http-api-v2-and-lambda).

## Logs and metrics

Logs are JSON by default; `LOG_FORMAT=text` is more convenient locally. Each response includes `x-request-id` to locate its trace. Do not log tokens, headers, bodies, or personal data.

### OpenTelemetry with OTLP

With authentication and database variables already exported and a reachable OTLP/HTTP collector:

```sh
export OTEL_SERVICE_NAME='wernyx-app-template'
export OTEL_EXPORTER_OTLP_ENDPOINT='http://localhost:4318'
cargo run --no-default-features --features auth-better-auth-jwt,otel
```

Exports include per-route duration and, outside Lambda, in-flight requests and pool state. `users.provisioned` counts accounts created on first access (`src/modules/users/infrastructure/metrics.rs`), a fact HTTP metrics cannot distinguish. See the [metrics guide](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/metrics.md) for conventions and variables.

`OTEL_METRICS_EXPORTER` selects `otlp` (default) or `emf` for CloudWatch. EMF writes metrics to stdout for CloudWatch Logs to extract. See [Exporter comparison](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/metrics-export.md#choosing-an-exporter).

### Errors to Sentry

Sentry is an application integration, not part of wernyx: `src/bootstrap/sentry.rs` starts the client in `main`, before the async runtime, and adds its `tracing` layers with `Components::tracing_layer`. It only sends with `SENTRY_DSN`:

```sh
export SENTRY_DSN='https://<key>@<org>.ingest.sentry.io/<project>'
export SENTRY_ENVIRONMENT='production'
```

| What happens | In Sentry |
|---|---|
| Internal error (`500`) | An issue titled by its cause (`Internal error: connection refused`), so different failures are different issues; the cause chain is the one in the logs, without PostgreSQL `DETAIL`/`HINT` |
| Panic | An issue titled by its message (`Panic: …`) |
| `5xx` seen by the trace layer ("response failed"), `503` (database unavailable, timeout), `4xx` | No issue; `INFO` and `WARN` events are breadcrumbs of the next one |

Each issue carries the request's `method`, `route`, `path`, `request_id` and, if hydrated, `user_id` (the local UUID): search the logs by `request_id`. The request ID is also the `api.request_id` tag, the same one the wernyx-angular frontend sets from `x-request-id`, so `api.request_id:<id>` finds the browser's error and the API's for one request. No headers, tokens, bodies, IP addresses or emails are sent (`send_default_pii` is off, and the core does not log them). Sentry does not receive traces or metrics: those go through OpenTelemetry. Availability alerts come from the metrics and `/health/ready`, not from issues.

On Lambda, the process is frozen between invocations: an event is sent when the instance runs again and may be lost if the instance is recycled first. To change what is sent, edit `layers()` and `title_by_cause` and keep their tests (`cargo test sentry`) passing.

### Lambda metrics and local testing

With `runtime-lambda,auth-better-auth-jwt,otel`, metrics are exported at the end of each invocation, after sending the response. For CloudWatch, `OTEL_METRICS_EXPORTER=emf` needs neither a layer nor network access. For another backend, use a collector layer and `OTEL_METRICS_EXPORTER=otlp`; `OTEL_EXPORTER_OTLP_METRICS_TEMPORALITY_PREFERENCE=delta` may be appropriate. See [Lambda export](https://github.com/wixet-com/wernyx/blob/main/crates/wernyx/docs/metrics-export.md#in-lambda).

To test with Cargo Lambda and a collector already configured on `localhost:4318` (for example OpenTelemetry Collector with an OTLP/HTTP receiver and `debug` exporter), run from the backend directory with the quick start variables exported:

```sh
cargo lambda watch --features runtime-lambda,auth-better-auth-jwt,otel -p 9010 \
  --env-var WERNYX_RUNTIME=lambda \
  --env-var DATABASE_URL="$DATABASE_URL" \
  --env-var CURSOR_HMAC_KEY="$CURSOR_HMAC_KEY" \
  --env-var AUTH_PROVIDER="$AUTH_PROVIDER" \
  --env-var AUTH_ISSUER="$AUTH_ISSUER" \
  --env-var AUTH_AUDIENCE="$AUTH_AUDIENCE" \
  --env-var AUTH_JWKS_URL="$AUTH_JWKS_URL" \
  --env-var MCP_RESOURCE_URL="$MCP_RESOURCE_URL" \
  --env-var OTEL_SERVICE_NAME=wernyx-app-template \
  --env-var OTEL_EXPORTER_OTLP_ENDPOINT=http://127.0.0.1:4318
```

In another terminal, with `ACCESS_TOKEN` from the quick start:

```sh
curl -H "Authorization: Bearer $ACCESS_TOKEN" \
  'http://127.0.0.1:9010/lambda-url/wernyx-app-template/notes?limit=1'
```

Each request triggers an export after the response. Cargo Lambda 1.3's `--env-file` does not accept all values; use `--env-var`.

For EMF, replace the last `--env-var` with `--env-var OTEL_METRICS_EXPORTER=emf`, without a collector. JSON lines containing `"_aws"` will appear for CloudWatch to convert into metrics.
