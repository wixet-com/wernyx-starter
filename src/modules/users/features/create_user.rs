use serde::Deserialize;
use utoipa::ToSchema;
use validator::Validate;
use wx_api::axum::{extract::State, http::StatusCode};

use super::super::{
    application::UseCases,
    domain::{model::NewUser, repository::UserRepository},
};
use wx_api::http::{ApiError, ApiErrorResponse, ValidatedJson};
use wx_api::input::trim;

#[derive(Debug, Deserialize, ToSchema, Validate)]
pub struct UserCreateRequest {
    /// Between 1 and 100 characters after trimming surrounding whitespace.
    #[schema(min_length = 1, max_length = 100, example = "Ana")]
    #[serde(deserialize_with = "trim")]
    #[validate(length(min = 1, max = 100))]
    pub first_name: String,
    /// Between 1 and 100 characters after trimming surrounding whitespace.
    #[schema(min_length = 1, max_length = 100, example = "García")]
    #[serde(deserialize_with = "trim")]
    #[validate(length(min = 1, max = 100))]
    pub last_name: String,
}

impl From<UserCreateRequest> for NewUser {
    fn from(request: UserCreateRequest) -> Self {
        Self {
            first_name: request.first_name,
            last_name: request.last_name,
        }
    }
}

#[utoipa::path(
    post,
    path = "/users",
    request_body = UserCreateRequest,
    responses(
        (status = 201, description = "User created"),
        (status = 400, description = "Malformed JSON", body = ApiErrorResponse),
        (status = 413, description = "Body too large", body = ApiErrorResponse),
        (status = 415, description = "Content-Type: application/json is required", body = ApiErrorResponse),
        (status = 422, description = "Missing fields, wrong types, or invalid names", body = ApiErrorResponse),
        (status = 500, description = "Persistence error", body = ApiErrorResponse)
    ),
    tag = "Users"
)]
pub async fn handler<R: UserRepository>(
    State(use_cases): State<UseCases<R>>,
    ValidatedJson(request): ValidatedJson<UserCreateRequest>,
) -> Result<StatusCode, ApiError> {
    let user = NewUser::from(request);

    use_cases.create_user(user).await?;

    Ok(StatusCode::CREATED)
}
