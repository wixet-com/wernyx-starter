use std::sync::Arc;

use schemars::JsonSchema;
use serde::Deserialize;
use utoipa::IntoParams;
use validator::Validate;

use super::super::domain::{
    model::Product,
    repository::{ProductFilters, ProductRepository, ProductSort},
};
use crate::modules::users::api::AppUser;
use wx_api::{
    application::ApplicationError,
    input::trim_optional,
    pagination::{CursorPage, ListQuery},
};
use wx_resource::{Owner, crud::Crud};

/// Product listing filters; `limit`, `after`, `sort` and `direction` come from [`ListQuery`].
#[wx_api::dto]
#[derive(Debug, Deserialize, IntoParams, JsonSchema, Validate)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub struct ListProductsFilters {
    /// Case-insensitive literal substring; % and _ are literal characters.
    #[serde(default, deserialize_with = "trim_optional")]
    #[validate(length(min = 1, max = 100), non_control_character)]
    pub name: Option<String>,
}

pub type ListProductsRequest = ListQuery<ProductSort, ListProductsFilters>;

/// Lists the authenticated user's products, optionally filtered by part of the name.
///
/// Returns one page; pass its `next_cursor` as `after`, with the same filters and order, to get
/// the next one.
#[wx_resource::operation(
    http(
        get = "/products",
        tag = "Products",
        response = "Page of owned products"
    ),
    mcp
)]
pub async fn list_products<R: ProductRepository>(
    crud: Crud<R>,
    user: Arc<AppUser>,
    query: ListProductsRequest,
) -> Result<CursorPage<Product>, ApplicationError> {
    let filters = ProductFilters {
        name: query.filters.name,
    };
    crud.list(Owner::of(&*user), query.page, filters).await
}
