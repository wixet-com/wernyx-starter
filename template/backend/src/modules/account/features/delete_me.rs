use wx_api::axum::{extract::State, http::StatusCode};

use super::super::application::UseCases;
use crate::modules::users::api::{AppUser, OwnedData, UserInUse, Users};
use wx_api::{
    auth::CurrentUser,
    http::{ApiError, ApiErrorResponse, Conflicts},
};
use wx_resource::Owner;

/// Deletes the account and all its data.
///
/// `409 user_in_use` means data was created during the deletion; repeating it completes the
/// deletion.
#[wx_api::endpoint]
#[utoipa::path(
    delete,
    path = "/me",
    responses(
        (status = 204, description = "Account and its data deleted"),
        (status = 404, description = "The account was already deleted", body = ApiErrorResponse),
        Conflicts<UserInUse>,
        (status = 500, description = "Persistence error; repeating the deletion completes it", body = ApiErrorResponse)
    ),
    tag = "Account"
)]
pub async fn handler<U: Users, D: OwnedData>(
    State(use_cases): State<UseCases<U, D>>,
    CurrentUser(user): CurrentUser<AppUser>,
) -> Result<StatusCode, ApiError> {
    use_cases.delete_account(Owner::of(&*user)).await?;
    Ok(StatusCode::NO_CONTENT)
}
