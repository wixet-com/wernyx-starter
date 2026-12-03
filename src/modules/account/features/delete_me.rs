use wx_api::axum::{extract::State, http::StatusCode};

use super::super::application::UseCases;
use crate::modules::{
    products::api::Products,
    users::api::{AppUser, Users},
};
use wx_api::{
    auth::CurrentUser,
    http::{ApiError, ApiErrorResponse},
};

#[utoipa::path(
    delete,
    path = "/me",
    security(("bearerAuth" = [])),
    responses(
        (status = 204, description = "Account and owned products deleted"),
        (status = 401, description = "No valid authenticated identity", body = ApiErrorResponse),
        (status = 403, description = "The identity has no linked local user", body = ApiErrorResponse),
        (status = 404, description = "The account was already deleted", body = ApiErrorResponse),
        (status = 409, description = "`user_in_use`: data was created during the deletion; repeating it completes the deletion", body = ApiErrorResponse),
        (status = 500, description = "Persistence error; repeating the deletion completes it", body = ApiErrorResponse),
        (status = 503, description = "Authentication provider unavailable", body = ApiErrorResponse)
    ),
    tag = "Account"
)]
pub async fn handler<U: Users, P: Products>(
    State(use_cases): State<UseCases<U, P>>,
    CurrentUser(user): CurrentUser<AppUser>,
) -> Result<StatusCode, ApiError> {
    use_cases.delete_account(user.id).await?;
    Ok(StatusCode::NO_CONTENT)
}
