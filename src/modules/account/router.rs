use utoipa::OpenApi;
use wx_api::axum::{
    Router,
    extract::FromRef,
    routing::{delete, get},
};

use super::{application::UseCases, features};
use crate::modules::{
    products::api::Products,
    users::api::{AppUser, Users},
};
use wx_api::auth::AuthService;
use wx_api::http::BearerAuth;

#[derive(OpenApi)]
#[openapi(
    paths(features::account_summary::handler, features::delete_me::handler),
    modifiers(&BearerAuth)
)]
struct AccountApi;

/// Estado de las rutas: casos de uso y autenticación (para `CurrentUser<AppUser>`).
#[derive(Clone)]
pub struct AccountState<U, P> {
    use_cases: UseCases<U, P>,
    auth: AuthService<AppUser>,
}

impl<U: Clone, P: Clone> FromRef<AccountState<U, P>> for UseCases<U, P> {
    fn from_ref(state: &AccountState<U, P>) -> Self {
        state.use_cases.clone()
    }
}

impl<U, P> FromRef<AccountState<U, P>> for AuthService<AppUser> {
    fn from_ref(state: &AccountState<U, P>) -> Self {
        state.auth.clone()
    }
}

/// `GET /me` es de `users`; bootstrap une ambos routers en la misma ruta con métodos distintos.
pub fn router<U: Users, P: Products>(
    users: U,
    products: P,
    auth: AuthService<AppUser>,
) -> (Router, utoipa::openapi::OpenApi) {
    let router = Router::new()
        .route("/me", delete(features::delete_me::handler::<U, P>))
        .route(
            "/me/summary",
            get(features::account_summary::handler::<U, P>),
        )
        .with_state(AccountState {
            use_cases: UseCases::new(users, products),
            auth,
        });
    (router, AccountApi::openapi())
}
