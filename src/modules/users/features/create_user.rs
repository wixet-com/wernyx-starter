use serde::Deserialize;
use utoipa::ToSchema;
use validator::Validate;
use wx_api::axum::{Json, extract::State, http::StatusCode};

use super::super::{
    application::UseCases,
    domain::{
        model::{NewUser, UserRecord},
        repository::UserRepository,
    },
};
use wx_api::http::{ApiError, ValidatedJson};
use wx_api::input::trim;

#[wx_api::dto]
#[derive(Debug, Deserialize, ToSchema, Validate)]
pub struct UserCreateRequest {
    /// Between 1 and 100 characters after trimming surrounding whitespace.
    #[schema(example = "Ana")]
    #[serde(deserialize_with = "trim")]
    #[validate(length(min = 1, max = 100))]
    pub first_name: String,
    /// Between 1 and 100 characters after trimming surrounding whitespace.
    #[schema(example = "García")]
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

#[wx_api::endpoint]
#[utoipa::path(
    post,
    path = "/users",
    responses(
        (status = 201, description = "User created", body = UserRecord)
    ),
    tag = "Users"
)]
pub async fn handler<R: UserRepository>(
    State(use_cases): State<UseCases<R>>,
    ValidatedJson(request): ValidatedJson<UserCreateRequest>,
) -> Result<(StatusCode, Json<UserRecord>), ApiError> {
    let user = use_cases.create_user(NewUser::from(request)).await?;
    Ok((StatusCode::CREATED, Json(user)))
}
