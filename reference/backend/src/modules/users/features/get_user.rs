use wernyx::axum::{Json, extract::State};

use super::super::{
    application::UseCases,
    domain::{model::UserRecord, repository::UserRepository},
};
use wernyx::http::{ApiError, ApiErrorResponse, ValidatedPath};
use wernyx::input::IdRequest;

#[wernyx::endpoint]
#[utoipa::path(
    get,
    path = "/users/{id}",
    responses(
        (status = 200, description = "User found", body = UserRecord),
        (status = 404, description = "User not found", body = ApiErrorResponse)
    ),
    tag = "Users"
)]
pub async fn handler<R: UserRepository>(
    State(use_cases): State<UseCases<R>>,
    ValidatedPath(request): ValidatedPath<IdRequest>,
) -> Result<Json<UserRecord>, ApiError> {
    Ok(Json(use_cases.get_user(request.id).await?))
}
