use crate::modules::{
    account, products,
    products::infrastructure::PostgresProductRepository,
    users,
    users::infrastructure::{PostgresUserRepository, UserMetrics},
};
use wx_api::{
    Application,
    components::{Auth, Cursors, Database, Mcp, Resources},
};

/// Components declared by `main`: the signature of `build_app` must match.
pub type AppResources = Resources<Database, Cursors, Auth, Mcp>;

pub async fn build_app(resources: AppResources) -> anyhow::Result<Application> {
    let pool = resources.pool();
    let signer = resources.cursor_signer();
    // `run` has already installed the metrics provider: instruments are created here, once.
    let user_metrics = UserMetrics::new(&wx_api::metrics::meter("users"));
    let user_repository = PostgresUserRepository::new(pool.clone(), user_metrics);
    let auth = resources.auth_service(user_repository.clone()).await?;
    // MCP uses the same resolver: the token's `sub` is the same local user as in the API.
    let tools = users::mcp::tools(user_repository.clone(), signer.clone());
    let mcp = resources
        .mcp(user_repository.clone(), tools)
        .await?
        .named(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    let product_repository = PostgresProductRepository::new(pool);
    // `account` coordinates the other two modules through their public interfaces.
    let (account_router, account_api) = account::router::router(
        users::api::service(user_repository.clone(), signer.clone()),
        products::api::service(product_repository.clone(), signer.clone()),
        auth.clone(),
    );
    let (user_router, mut openapi) =
        users::router::router(user_repository, signer.clone(), auth.clone());
    let (product_router, product_api) = products::router::router(product_repository, signer, auth);
    openapi.merge(product_api);
    openapi.merge(account_api);
    let router = user_router.merge(product_router).merge(account_router);
    Ok(Application::new(router, openapi).with_mcp(mcp))
}
