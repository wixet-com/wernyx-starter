use wx_api::axum::{extract::State, http::StatusCode};

use super::super::{api::UserInUse, application::UseCases, domain::repository::UserRepository};
use wx_api::http::{ApiError, ApiErrorResponse, Conflicts, ValidatedPath};
use wx_api::input::IdRequest;

#[wx_api::endpoint]
#[utoipa::path(
    delete,
    path = "/users/{id}",
    responses(
        (status = 204, description = "User deleted"),
        (status = 404, description = "User not found", body = ApiErrorResponse),
        Conflicts<UserInUse>
    ),
    tag = "Users"
)]
pub async fn handler<R: UserRepository>(
    State(use_cases): State<UseCases<R>>,
    ValidatedPath(request): ValidatedPath<IdRequest>,
) -> Result<StatusCode, ApiError> {
    use_cases.delete_user(request.id).await?;
    Ok(StatusCode::NO_CONTENT)
}
