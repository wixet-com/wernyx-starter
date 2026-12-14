use wernyx::utoipa_axum::router::OpenApiRouter;

use super::{
    application::UseCases,
    domain::{model::AppUser, repository::UserRepository},
    features,
};
use wernyx::auth::AuthService;
use wernyx::mcp::{Endpoints, Tools};

/// Route state: use cases and authentication (for `CurrentUser<AppUser>`).
#[derive(Clone, wernyx::FromRef)]
pub struct UsersState<R> {
    use_cases: UseCases<R>,
    auth: AuthService<AppUser>,
}

/// `GET /me` and the `whoami` tool, from the same use cases. The handler's method and path
/// come from its `#[utoipa::path]`.
pub fn endpoints<R: UserRepository>(
    repository: R,
    auth: AuthService<AppUser>,
) -> Endpoints<AppUser> {
    let use_cases = UseCases::new(repository);
    let tools = Tools::new().tool(features::me::tool::<R>(use_cases.clone()));
    let router = OpenApiRouter::new()
        .routes(wernyx::routes!(features::me::handler::<R>))
        .with_state(UsersState { use_cases, auth });
    Endpoints::new(router, tools)
}
