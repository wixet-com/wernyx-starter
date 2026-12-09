use wx_api::utoipa_axum::router::OpenApiRouter;

use super::{application::UseCases, features};
use crate::modules::{
    products::api::Products,
    users::api::{AppUser, Users},
};
use wx_api::{auth::AuthService, mcp::Endpoints};

/// Route state: use cases and authentication (for `CurrentUser<AppUser>`).
#[derive(Clone, wx_api::FromRef)]
pub struct AccountState<U, P> {
    use_cases: UseCases<U, P>,
    auth: AuthService<AppUser>,
}

/// Routes and their OpenAPI; no tools (deleting the account is not one). `GET /me` belongs to
/// `users`; bootstrap merges both routers on the same path with different methods.
pub fn endpoints<U: Users, P: Products>(
    users: U,
    products: P,
    auth: AuthService<AppUser>,
) -> Endpoints<AppUser> {
    let router = OpenApiRouter::new()
        .routes(wx_api::routes!(features::delete_me::handler::<U, P>))
        .routes(wx_api::routes!(features::account_summary::handler::<U, P>))
        .with_state(AccountState {
            use_cases: UseCases::new(users, products),
            auth,
        });
    Endpoints::from_router(router)
}
