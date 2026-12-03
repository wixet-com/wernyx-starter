use wx_api::axum::Json;
use wx_api::axum::extract::State;

use super::super::{
    application::UseCases,
    domain::{model::AppUser, repository::UserRepository},
};
use wx_api::{
    auth::CurrentUser,
    http::{ApiError, ApiErrorResponse},
};

#[utoipa::path(
    get,
    path = "/me",
    security(("bearerAuth" = [])),
    responses(
        (status = 200, description = "Authenticated local user", body = AppUser),
        (status = 401, description = "No valid authenticated identity", body = ApiErrorResponse),
        (status = 403, description = "The identity has no linked local user", body = ApiErrorResponse),
        (status = 500, description = "Hydration error", body = ApiErrorResponse),
        (status = 503, description = "Authentication provider unavailable", body = ApiErrorResponse)
    ),
    tag = "Users"
)]
pub async fn handler<R: UserRepository>(
    State(use_cases): State<UseCases<R>>,
    CurrentUser(user): CurrentUser<AppUser>,
) -> Result<Json<AppUser>, ApiError> {
    Ok(Json(use_cases.me((*user).clone())))
}
