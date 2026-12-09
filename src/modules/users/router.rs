use wx_api::utoipa_axum::router::OpenApiRouter;

use super::domain::repository::ProfileRepository;
use super::{
    application::UseCases,
    domain::{model::AppUser, repository::UserRepository},
    features,
};
use wx_api::auth::AuthService;
use wx_api::pagination::CursorSigner;
use wx_resource::{SingularState, singular::Singular};

/// Route state: use cases and authentication (for `CurrentUser<AppUser>`).
#[derive(Clone, wx_api::FromRef)]
pub struct UsersState<R> {
    use_cases: UseCases<R>,
    auth: AuthService<AppUser>,
}

/// Routes and their OpenAPI: each handler's method and path come from its `#[utoipa::path]`.
pub fn router<R: UserRepository>(
    repository: R,
    signer: CursorSigner,
    auth: AuthService<AppUser>,
) -> OpenApiRouter {
    OpenApiRouter::new()
        .routes(wx_api::routes!(
            features::get_user::handler::<R>,
            features::delete_user::handler::<R>,
        ))
        .routes(wx_api::routes!(
            features::list_users::handler::<R>,
            features::create_user::handler::<R>,
        ))
        .routes(wx_api::routes!(features::me::handler::<R>))
        .with_state(UsersState {
            use_cases: UseCases::new(repository, signer),
            auth,
        })
}

/// `GET` and `PATCH /me/profile`: the profile declared with `resource!` in
/// `features/profile.rs`.
pub fn profile_router<P: ProfileRepository>(
    profiles: P,
    auth: AuthService<AppUser>,
) -> OpenApiRouter {
    features::profile::ProfileResource::router(SingularState::new(Singular::new(profiles), auth))
}
