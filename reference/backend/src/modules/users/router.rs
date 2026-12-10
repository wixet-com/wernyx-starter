use wx_api::utoipa_axum::router::OpenApiRouter;

use super::domain::repository::ProfileRepository;
use super::{
    application::UseCases,
    domain::{model::AppUser, repository::UserRepository},
    features,
};
use wx_api::auth::AuthService;
use wx_api::mcp::{Endpoints, Tools};
use wx_api::pagination::CursorSigner;
use wx_resource::{SingularState, singular::Singular};

/// Route state: use cases and authentication (for `CurrentUser<AppUser>`).
#[derive(Clone, wx_api::FromRef)]
pub struct UsersState<R> {
    use_cases: UseCases<R>,
    auth: AuthService<AppUser>,
}

/// Routes, with their OpenAPI, and tools, from the same use cases. Each handler's method and
/// path come from its `#[utoipa::path]`.
pub fn endpoints<R: UserRepository>(
    repository: R,
    signer: CursorSigner,
    auth: AuthService<AppUser>,
) -> Endpoints<AppUser> {
    let use_cases = UseCases::new(repository, signer);
    let tools = Tools::new().tool(features::me::tool::<R>(use_cases.clone()));
    let router = OpenApiRouter::new()
        .routes(wx_api::routes!(
            features::get_user::handler::<R>,
            features::delete_user::handler::<R>,
        ))
        .routes(wx_api::routes!(
            features::list_users::handler::<R>,
            features::create_user::handler::<R>,
        ))
        .routes(wx_api::routes!(features::me::handler::<R>))
        .with_state(UsersState { use_cases, auth });
    Endpoints::new(router, tools)
}

/// `GET` and `PATCH /me/profile` and their tools: the profile declared with `resource!` in
/// `features/profile.rs`.
pub fn profile_endpoints<P: ProfileRepository>(
    profiles: P,
    auth: AuthService<AppUser>,
) -> Endpoints<AppUser> {
    features::profile::ProfileResource::endpoints(SingularState::new(Singular::new(profiles), auth))
}
