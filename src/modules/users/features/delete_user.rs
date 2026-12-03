use wx_api::axum::{
    extract::{Path, State},
    http::StatusCode,
};

use super::super::{application::UseCases, domain::repository::UserRepository};
use wx_api::http::{ApiError, ApiErrorResponse};
use wx_api::input::IdRequest;

#[utoipa::path(
    delete,
    path = "/users/{id}",
    params(IdRequest),
    responses(
        (status = 204, description = "User deleted"),
        (status = 400, description = "ID is not a valid UUID"),
        (status = 404, description = "User not found", body = ApiErrorResponse),
        (status = 409, description = "`user_in_use`: other modules still have data of the user", body = ApiErrorResponse),
        (status = 500, description = "Persistence error", body = ApiErrorResponse)
    ),
    tag = "Users"
)]
pub async fn handler<R: UserRepository>(
    State(use_cases): State<UseCases<R>>,
    Path(request): Path<IdRequest>,
) -> Result<StatusCode, ApiError> {
    use_cases.delete_user(request.id).await?;
    Ok(StatusCode::NO_CONTENT)
}
