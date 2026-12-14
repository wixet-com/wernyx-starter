use wernyx::axum::{extract::State, http::StatusCode};

use super::super::application::UseCases;
use crate::modules::{
    products::api::Products,
    users::api::{AppUser, UserInUse, Users},
};
use wernyx::{
    auth::CurrentUser,
    http::{ApiError, ApiErrorResponse, Conflicts},
};
use wernyx_resource::Owner;

/// Deletes the account and its products.
///
/// `409 user_in_use` means data was created during the deletion; repeating it completes the
/// deletion.
#[wernyx::endpoint]
#[utoipa::path(
    delete,
    path = "/me",
    responses(
        (status = 204, description = "Account and owned products deleted"),
        (status = 404, description = "The account was already deleted", body = ApiErrorResponse),
        Conflicts<UserInUse>,
        (status = 500, description = "Persistence error; repeating the deletion completes it", body = ApiErrorResponse)
    ),
    tag = "Account"
)]
pub async fn handler<U: Users, P: Products>(
    State(use_cases): State<UseCases<U, P>>,
    CurrentUser(user): CurrentUser<AppUser>,
) -> Result<StatusCode, ApiError> {
    use_cases.delete_account(Owner::of(&*user)).await?;
    Ok(StatusCode::NO_CONTENT)
}
