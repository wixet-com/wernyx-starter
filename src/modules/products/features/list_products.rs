use serde::Deserialize;
use utoipa::IntoParams;
use validator::Validate;
use wx_api::axum::{Json, extract::State};

use super::super::{
    application::{ListProductsInput, UseCases},
    domain::{
        model::Product,
        repository::{ProductRepository, ProductSort},
    },
};
use crate::modules::users::api::AppUser;
use wx_api::{
    auth::CurrentUser,
    http::{ApiError, ApiErrorResponse, ValidatedQuery},
    input::trim_optional,
    pagination::{CursorPage, SortDirection, default_page_limit},
};

#[derive(Debug, Deserialize, IntoParams, Validate)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub struct ListProductsRequest {
    #[serde(default = "default_page_limit")]
    #[validate(range(min = 1, max = 100))]
    #[param(minimum = 1, maximum = 100, default = 20)]
    pub limit: u16,
    #[validate(length(min = 1, max = 4096))]
    #[param(min_length = 1, max_length = 4096)]
    pub after: Option<String>,
    #[serde(default)]
    #[param(inline, default = "id")]
    pub sort: ProductSort,
    #[serde(default)]
    #[param(inline, default = "desc")]
    pub direction: SortDirection,
    /// Case-insensitive literal substring; % and _ are literal characters.
    #[serde(default, deserialize_with = "trim_optional")]
    #[validate(length(min = 1, max = 100), non_control_character)]
    #[param(min_length = 1, max_length = 100)]
    pub name: Option<String>,
}

impl ListProductsRequest {
    pub(super) fn into_input(self) -> ListProductsInput {
        ListProductsInput {
            limit: self.limit,
            sort: self.sort,
            direction: self.direction,
            name: self.name,
            after: self.after,
        }
    }
}

#[utoipa::path(
    get,
    path = "/products",
    params(ListProductsRequest),
    responses(
        (status = 200, description = "Page of owned products", body = CursorPage<Product>),
        (status = 400, description = "Invalid parameters or cursor", body = ApiErrorResponse),
        (status = 401, description = "Authentication required", body = ApiErrorResponse),
        (status = 403, description = "Identity without a local user", body = ApiErrorResponse),
        (status = 422, description = "Invalid parameters", body = ApiErrorResponse),
        (status = 500, description = "Internal error", body = ApiErrorResponse),
        (status = 503, description = "Authentication unavailable", body = ApiErrorResponse)
    ),
    security(("bearerAuth" = [])),
    tag = "Products"
)]
pub async fn handler<R: ProductRepository>(
    State(use_cases): State<UseCases<R>>,
    CurrentUser(user): CurrentUser<AppUser>,
    ValidatedQuery(request): ValidatedQuery<ListProductsRequest>,
) -> Result<Json<CursorPage<Product>>, ApiError> {
    Ok(Json(
        use_cases
            .list_products(user.id, request.into_input())
            .await?,
    ))
}
