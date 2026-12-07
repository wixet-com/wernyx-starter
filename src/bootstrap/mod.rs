use crate::modules::{
    account, products,
    products::infrastructure::PostgresProductRepository,
    users,
    users::{
        api::AppUser,
        infrastructure::{PostgresUserRepository, UserMetrics},
    },
};
use wx_api::{
    Application,
    auth::AuthService,
    components::{Auth, Cursors, Database, Mcp, Resources},
    mcp::Tools,
    pagination::CursorSigner,
    utoipa_axum::router::OpenApiRouter,
};

#[cfg(test)]
mod contract_tests;
pub mod sentry;

/// Components declared by `main`: the signature of `build_app` must match.
pub type AppResources = Resources<Database, Cursors, Auth, Mcp>;

pub async fn build_app(resources: AppResources) -> anyhow::Result<Application> {
    let pool = resources.pool();
    let signer = resources.cursor_signer();
    // `run` has already installed the metrics provider: instruments are created here, once.
    let user_metrics = UserMetrics::new(&wx_api::metrics::meter("users"));
    let user_repository = PostgresUserRepository::new(pool.clone(), user_metrics);
    let auth = resources.auth_service(user_repository.clone()).await?;
    let product_repository = PostgresProductRepository::new(pool);
    let composition = compose(user_repository.clone(), product_repository, signer, auth);
    // MCP uses the same resolver: the token's `sub` is the same local user as in the API.
    let mcp = resources.mcp(user_repository, composition.tools).await?;
    // The `Cargo.toml` name, version and description: OpenAPI `info` and MCP `serverInfo`.
    Ok(Application::from_router(wx_api::service_info!(), composition.router).with_mcp(mcp))
}

/// What the application exposes: its routes, with their OpenAPI document, and its MCP tools.
struct Composition {
    router: OpenApiRouter,
    tools: Tools<AppUser>,
}

/// Composes the modules. `build_app` and the contract test (`contract_tests.rs`) use this same
/// function, so the published contract is the one the application serves.
fn compose(
    user_repository: PostgresUserRepository,
    product_repository: PostgresProductRepository,
    signer: CursorSigner,
    auth: AuthService<AppUser>,
) -> Composition {
    let tools = users::mcp::tools(user_repository.clone(), signer.clone()).merge(
        products::mcp::tools(product_repository.clone(), signer.clone()),
    );
    // `account` coordinates the other two modules through their public interfaces.
    let account_router = account::router::router(
        users::api::service(user_repository.clone(), signer.clone()),
        products::api::service(product_repository.clone(), signer.clone()),
        auth.clone(),
    );
    // Each module's router carries its OpenAPI: merging the routers merges the document.
    let router = users::router::router(user_repository, signer.clone(), auth.clone())
        .merge(products::router::router(product_repository, signer, auth))
        .merge(account_router);
    Composition { router, tools }
}
