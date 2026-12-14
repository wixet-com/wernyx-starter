use crate::modules::{
    account, notes,
    notes::infrastructure::PostgresNoteRepository,
    users,
    users::{
        api::AppUser,
        infrastructure::{PostgresUserRepository, UserMetrics},
    },
};
use wernyx::{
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
    let user_metrics = UserMetrics::new(&wernyx::metrics::meter("users"));
    let user_repository = PostgresUserRepository::new(pool.clone(), user_metrics);
    let auth = resources.auth_service(user_repository.clone()).await?;
    let note_repository = PostgresNoteRepository::new(pool);
    let (router, tools) =
        compose(user_repository.clone(), note_repository, signer, auth).into_parts();
    // MCP uses the same resolver: the token's `sub` is the same local user as in the API.
    let mcp = resources.mcp(user_repository, tools).await?;
    // The `Cargo.toml` name, version and description: OpenAPI `info` and MCP `serverInfo`.
    Ok(Application::from_router(wernyx::service_info!(), router).with_mcp(mcp))
}

/// Composes the modules: each one's routes and tools, built from one state. `build_app` and the
/// contract test (`contract_tests.rs`) use this same function, so the published contract is
/// the one the application serves, and the PostgreSQL integration tests run it over a real
/// database. A new module adds its `endpoints` here.
pub(crate) fn compose(
    user_repository: PostgresUserRepository,
    note_repository: PostgresNoteRepository,
    signer: CursorSigner,
    auth: AuthService<AppUser>,
) -> Endpoints<AppUser> {
    // `DELETE /me` deletes the data of every module that has it, in order, then the user. Several
    // modules go as a tuple: `(notes::api::service(..), tasks::api::service(..))`.
    let account = account::router::endpoints(
        users::api::service(user_repository.clone()),
        notes::api::service(note_repository.clone(), signer.clone()),
        auth.clone(),
    );
    users::router::endpoints(user_repository, auth.clone())
        .merge(notes::router::endpoints(note_repository, signer, auth))
        .merge(account)
}
