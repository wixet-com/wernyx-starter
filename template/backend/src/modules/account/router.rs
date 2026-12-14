use wernyx::utoipa_axum::router::OpenApiRouter;

use super::{application::UseCases, features};
use crate::modules::users::api::{AppUser, OwnedData, Users};
use wernyx::{auth::AuthService, mcp::Endpoints};

/// Route state: use cases and authentication (for `CurrentUser<AppUser>`).
#[derive(Clone, wernyx::FromRef)]
pub struct AccountState<U, D> {
    use_cases: UseCases<U, D>,
    auth: AuthService<AppUser>,
}

/// Routes and their OpenAPI; no tools (deleting the account is not one). `GET /me` belongs to
/// `users`; bootstrap merges both routers on the same path with different methods.
pub fn endpoints<U: Users, D: OwnedData>(
    users: U,
    owned: D,
    auth: AuthService<AppUser>,
) -> Endpoints<AppUser> {
    let router = OpenApiRouter::new()
        .routes(wernyx::routes!(features::delete_me::handler::<U, D>))
        .with_state(AccountState {
            use_cases: UseCases::new(users, owned),
            auth,
        });
    Endpoints::from_router(router)
}
