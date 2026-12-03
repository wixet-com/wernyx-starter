use wx_api::axum::{
    extract::{Path, State},
    http::StatusCode,
};

use super::super::{application::UseCases, domain::repository::ProductRepository};
use crate::modules::users::api::AppUser;
use wx_api::{
    auth::CurrentUser,
    http::{ApiError, ApiErrorResponse},
    input::IdRequest,
};

#[utoipa::path(
    delete,
    path = "/products/{id}",
    params(IdRequest),
    responses(
        (status = 204, description = "Product deleted"),
        (status = 400, description = "Invalid UUID ID", body = ApiErrorResponse),
        (status = 401, description = "Authentication required", body = ApiErrorResponse),
        (status = 403, description = "Identity without a local user", body = ApiErrorResponse),
        (status = 404, description = "Product not found", body = ApiErrorResponse),
        (status = 500, description = "Internal error", body = ApiErrorResponse),
        (status = 503, description = "Authentication unavailable", body = ApiErrorResponse)
    ),
    security(("bearerAuth" = [])),
    tag = "Products"
)]
pub async fn handler<R: ProductRepository>(
    State(use_cases): State<UseCases<R>>,
    CurrentUser(user): CurrentUser<AppUser>,
    Path(request): Path<IdRequest>,
) -> Result<StatusCode, ApiError> {
    use_cases.delete_product(user.id, request.id).await?;
    Ok(StatusCode::NO_CONTENT)
}
