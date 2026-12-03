use serde::Deserialize;
use utoipa::ToSchema;
use validator::Validate;
use wx_api::axum::{Json, extract::State, http::StatusCode};

use super::super::{
    application::UseCases,
    domain::{
        model::{NewProduct, Product},
        repository::ProductRepository,
    },
};
use crate::modules::users::api::AppUser;
use wx_api::{
    auth::CurrentUser,
    http::{ApiError, ApiErrorResponse, ValidatedJson},
    input::trim,
};

#[derive(Debug, Deserialize, ToSchema, Validate)]
#[serde(deny_unknown_fields)]
pub struct ProductCreateRequest {
    #[serde(deserialize_with = "trim")]
    #[validate(length(min = 1, max = 100), non_control_character)]
    #[schema(min_length = 1, max_length = 100, example = "Keyboard")]
    pub name: String,
    #[serde(deserialize_with = "trim")]
    #[validate(length(min = 1, max = 2000), non_control_character)]
    #[schema(min_length = 1, max_length = 2000)]
    pub description: String,
}

impl From<ProductCreateRequest> for NewProduct {
    fn from(request: ProductCreateRequest) -> Self {
        Self {
            name: request.name,
            description: request.description,
        }
    }
}

#[utoipa::path(
    post,
    path = "/products",
    request_body = ProductCreateRequest,
    responses(
        (status = 201, description = "Product created", body = Product),
        (status = 400, description = "Malformed JSON", body = ApiErrorResponse),
        (status = 401, description = "Authentication required", body = ApiErrorResponse),
        (status = 403, description = "Identity without a local user", body = ApiErrorResponse),
        (status = 413, description = "Body too large", body = ApiErrorResponse),
        (status = 415, description = "JSON required", body = ApiErrorResponse),
        (status = 422, description = "Invalid input", body = ApiErrorResponse),
        (status = 500, description = "Internal error", body = ApiErrorResponse),
        (status = 503, description = "Authentication unavailable", body = ApiErrorResponse)
    ),
    security(("bearerAuth" = [])),
    tag = "Products"
)]
pub async fn handler<R: ProductRepository>(
    State(use_cases): State<UseCases<R>>,
    CurrentUser(user): CurrentUser<AppUser>,
    ValidatedJson(request): ValidatedJson<ProductCreateRequest>,
) -> Result<(StatusCode, Json<Product>), ApiError> {
    let product = use_cases
        .create_product(user.id, NewProduct::from(request))
        .await?;
    Ok((StatusCode::CREATED, Json(product)))
}
