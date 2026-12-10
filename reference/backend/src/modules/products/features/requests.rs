//! The validated inputs of the products operations and their conversion to the domain types
//! the repository takes.

use schemars::JsonSchema;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use validator::Validate;

use super::super::domain::{
    model::{NewProduct, ProductChanges},
    repository::{ProductFilters, ProductSort},
};
use wx_api::{
    input::{multiline_text, trim, trim_multiline, trim_multiline_some, trim_optional, trim_some},
    pagination::ListQuery,
};

#[wx_api::dto]
#[derive(Debug, Deserialize, ToSchema, JsonSchema, Validate)]
#[serde(deny_unknown_fields)]
pub struct ProductCreateRequest {
    /// One line: control characters, line breaks included, are rejected.
    #[serde(deserialize_with = "trim")]
    #[validate(length(min = 1, max = 100), non_control_character)]
    #[schema(example = "Keyboard")]
    pub name: String,
    /// Several lines: line breaks are kept (`\r\n` and `\r` become `\n`); tabs and other
    /// control characters are rejected.
    #[serde(deserialize_with = "trim_multiline")]
    #[validate(length(min = 1, max = 2000), custom(function = "multiline_text"))]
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

/// Fields to change; a field left out keeps its value.
#[wx_api::dto]
#[derive(Debug, Deserialize, ToSchema, JsonSchema, Validate)]
#[serde(deny_unknown_fields)]
pub struct ProductUpdateRequest {
    /// One line: control characters, line breaks included, are rejected.
    #[serde(default, deserialize_with = "trim_some")]
    #[validate(length(min = 1, max = 100), non_control_character)]
    #[schema(example = "Keyboard")]
    pub name: Option<String>,
    /// Several lines: line breaks are kept (`\r\n` and `\r` become `\n`); tabs and other
    /// control characters are rejected.
    #[serde(default, deserialize_with = "trim_multiline_some")]
    #[validate(length(min = 1, max = 2000), custom(function = "multiline_text"))]
    pub description: Option<String>,
}

impl From<ProductUpdateRequest> for ProductChanges {
    fn from(request: ProductUpdateRequest) -> Self {
        Self {
            name: request.name,
            description: request.description,
        }
    }
}

/// Product listing filters; `limit`, `after`, `sort` and `direction` come from [`ListQuery`].
#[wx_api::dto]
#[derive(Debug, Deserialize, IntoParams, JsonSchema, Validate)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub struct ListProductsFilters {
    /// Case-insensitive literal substring; % and _ are literal characters. One line: control
    /// characters, line breaks included, are rejected.
    #[serde(default, deserialize_with = "trim_optional")]
    #[validate(length(min = 1, max = 100), non_control_character)]
    pub name: Option<String>,
}

impl From<ListProductsFilters> for ProductFilters {
    fn from(filters: ListProductsFilters) -> Self {
        Self { name: filters.name }
    }
}

pub type ListProductsRequest = ListQuery<ProductSort, ListProductsFilters>;
