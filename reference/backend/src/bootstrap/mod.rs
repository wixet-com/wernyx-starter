use crate::modules::{
    account, products,
    products::infrastructure::{PostgresProductRepository, PostgresVariantRepository},
    users,
    users::{
        api::AppUser,
        infrastructure::{PostgresProfileRepository, PostgresUserRepository, UserMetrics},
    },
};
use wx_api::{
    Application,
    auth::AuthService,
    components::{Auth, Cursors, Database, Mcp, Resources},
    mcp::Endpoints,
    pagination::CursorSigner,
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
    let profile_repository = PostgresProfileRepository::new(pool.clone());
    let product_repository = PostgresProductRepository::new(pool.clone());
    let variant_repository = PostgresVariantRepository::new(pool);
    let (router, tools) = compose(
        user_repository.clone(),
        profile_repository,
        product_repository,
        variant_repository,
        signer,
        auth,
    )
    .into_parts();
    // MCP uses the same resolver: the token's `sub` is the same local user as in the API.
    let mcp = resources.mcp(user_repository, tools).await?;
    // The `Cargo.toml` name, version and description: OpenAPI `info` and MCP `serverInfo`.
    Ok(Application::from_router(wx_api::service_info!(), router).with_mcp(mcp))
}

/// Composes the modules: each one's routes and tools, built from one state. `build_app` and the
/// contract test (`contract_tests.rs`) use this same function, so the published contract is
/// the one the application serves.
fn compose(
    user_repository: PostgresUserRepository,
    profile_repository: PostgresProfileRepository,
    product_repository: PostgresProductRepository,
    variant_repository: PostgresVariantRepository,
    signer: CursorSigner,
    auth: AuthService<AppUser>,
) -> Endpoints<AppUser> {
    // `account` coordinates the other two modules through their public interfaces.
    let account = account::router::endpoints(
        users::api::service(user_repository.clone(), signer.clone()),
        products::api::service(product_repository.clone(), signer.clone()),
        auth.clone(),
    );
    users::router::endpoints(user_repository, signer.clone(), auth.clone())
        .merge(users::router::profile_endpoints(
            profile_repository,
            auth.clone(),
        ))
        .merge(products::router::endpoints(
            product_repository,
            signer.clone(),
            auth.clone(),
        ))
        .merge(products::router::variant_endpoints(
            variant_repository,
            signer,
            auth,
        ))
        .merge(account)
}
