use wernyx::Components;

mod bootstrap;
mod modules;

fn main() -> Result<(), wernyx::Error> {
    // Sentry starts before the async runtime, as it requires; without `SENTRY_DSN` it sends
    // nothing. The guard sends the pending events when `main` returns. See
    // `bootstrap::sentry` for what is sent.
    let _sentry = bootstrap::sentry::init();
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("the tokio runtime starts")
        .block_on(serve())
}

async fn serve() -> Result<(), wernyx::Error> {
    // Each declaration makes `run` read and validate its configuration from the environment
    // before calling `build_app`, which receives the already built components:
    // - `.database()`: `DATABASE_URL` (optional `DATABASE_POOL_MAX_SIZE` and
    //   `DATABASE_POOL_TIMEOUT_SECONDS`).
    // - `.cursors()`: `CURSOR_HMAC_KEY`.
    // - `.auth()`: `AUTH_PROVIDER` and that provider's variables.
    // - `.mcp()`: `MCP_RESOURCE_URL`, the exact public URL of `/mcp` (audience of the MCP
    //   server's OAuth tokens; different from `AUTH_AUDIENCE`).
    // Always: `LOG_FORMAT`, `RUST_LOG`, `WERNYX_RUNTIME`, `PORT`, `REQUEST_TIMEOUT_SECONDS`,
    // `CORS_ALLOWED_ORIGINS`, and `OTEL_*`. `.env` is not loaded. Sentry: `SENTRY_DSN`,
    // `SENTRY_ENVIRONMENT` and `SENTRY_RELEASE`, all optional.
    //
    // If a value does not come from the environment (for example, an AWS Secrets Manager
    // secret), use `.database_with(DatabaseConfig::new(url))` or
    // `.cursors_with(CursorSigner::from_base64(..)?)` instead of `std::env::set_var`. See
    // "Configuration from code" in `wernyx::guides::components` and the variables in
    // `wernyx::guides::configuration`.
    //
    // `RUST_LIB_BACKTRACE=1` adds to each "Internal error" log where the error was created.
    wernyx::run(
        Components::new()
            .database()
            .cursors()
            .auth()
            .mcp()
            .tracing_layer(bootstrap::sentry::layers()),
        bootstrap::build_app,
    )
    .await
}
