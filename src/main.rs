use wx_api::Components;

mod bootstrap;
mod modules;

#[tokio::main]
async fn main() -> Result<(), wx_api::Error> {
    // Each declaration makes `run` read and validate its configuration from the environment
    // before calling `build_app`, which receives the already built components:
    // - `.database()`: `DATABASE_URL` (optional `DATABASE_POOL_MAX_SIZE` and
    //   `DATABASE_POOL_TIMEOUT_SECONDS`).
    // - `.cursors()`: `CURSOR_HMAC_KEY`.
    // - `.auth()`: `AUTH_PROVIDER` and that provider's variables.
    // - `.mcp()`: `MCP_RESOURCE_URL`, the exact public URL of `/mcp` (audience of the MCP
    //   server's OAuth tokens; different from `AUTH_AUDIENCE`).
    // Always: `LOG_FORMAT`, `RUST_LOG`, `WX_RUNTIME`, `PORT`, `REQUEST_TIMEOUT_SECONDS`,
    // `CORS_ALLOWED_ORIGINS`, and `OTEL_*`. `.env` is not loaded.
    //
    // If a value does not come from the environment (for example, an AWS Secrets Manager
    // secret), use `.database_with(DatabaseConfig::new(url))` or
    // `.cursors_with(CursorSigner::from_base64(..)?)` instead of `std::env::set_var`. See
    // «Configuration from code» in `wx_api::guides::components` and the variables in
    // `wx_api::guides::configuration`.
    //
    // `RUST_LIB_BACKTRACE=1` adds to each "Internal error" log where the error was created.
    wx_api::run(
        Components::new().database().cursors().auth().mcp(),
        bootstrap::build_app,
    )
    .await
}
