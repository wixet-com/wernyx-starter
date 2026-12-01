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

/// Componentes que declara `main`: la firma de `build_app` debe coincidir.
pub type AppResources = Resources<Database, Cursors, Auth, Mcp>;

pub async fn build_app(resources: AppResources) -> anyhow::Result<Application> {
    let pool = resources.pool();
    let signer = resources.cursor_signer();
    // `run` ya instaló el proveedor de métricas: los instrumentos se crean aquí, una vez.
    let user_metrics = UserMetrics::new(&wx_api::metrics::meter("users"));
    let user_repository = PostgresUserRepository::new(pool.clone(), user_metrics);
    let auth = resources.auth_service(user_repository.clone()).await?;
    // MCP usa el mismo resolver: el `sub` del token es el mismo usuario local que en la API.
    let tools = users::mcp::tools(user_repository.clone(), signer.clone());
    let mcp = resources
        .mcp(user_repository.clone(), tools)
        .await?
        .named(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    let product_repository = PostgresProductRepository::new(pool);
    // `account` coordina los otros dos módulos a través de sus interfaces públicas.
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
