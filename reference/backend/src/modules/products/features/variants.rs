//! A product's variants: a collection nested in the user's products. Listing and creating are
//! under the product (`/products/{product_id}/variants`), the variant's own operations at
//! `/variants/{id}`; a missing product or another user's answers `not_found`.

use schemars::JsonSchema;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use validator::Validate;
use wernyx::input::{trim, trim_some};

use super::super::domain::{
    model::{NewVariant, Variant, VariantChanges},
    repository::{VariantFilters, VariantPagination, VariantRepository},
};
use crate::modules::users::api::AppUser;

wernyx_resource::resource! {
    /// The variants of the authenticated user's products, through REST and MCP.
    pub Variants<R: VariantRepository>: Variant {
        parent: "/products/{product_id}",
        path: "/variants",
        tag: "Products",
        user: AppUser,
        operations: [
            list(ListVariantsFilters, pagination = VariantPagination),
            get,
            create(VariantCreateRequest),
            update(VariantUpdateRequest),
            delete,
        ],
    }
}

#[wernyx::dto]
#[derive(Debug, Deserialize, ToSchema, JsonSchema, Validate)]
#[serde(deny_unknown_fields)]
pub struct VariantCreateRequest {
    /// One line: control characters, line breaks included, are rejected.
    #[serde(deserialize_with = "trim")]
    #[validate(length(min = 1, max = 100), non_control_character)]
    #[schema(example = "Spanish layout")]
    pub name: String,
    #[validate(range(min = 0, max = 1_000_000_000))]
    #[schema(example = 4999)]
    pub price_cents: i64,
}

impl From<VariantCreateRequest> for NewVariant {
    fn from(request: VariantCreateRequest) -> Self {
        Self {
            name: request.name,
            price_cents: request.price_cents,
        }
    }
}

/// Fields to change; a field left out keeps its value.
#[wernyx::dto]
#[derive(Debug, Deserialize, ToSchema, JsonSchema, Validate)]
#[serde(deny_unknown_fields)]
pub struct VariantUpdateRequest {
    /// One line: control characters, line breaks included, are rejected.
    #[serde(default, deserialize_with = "trim_some")]
    #[validate(length(min = 1, max = 100), non_control_character)]
    #[schema(example = "Spanish layout")]
    pub name: Option<String>,
    #[serde(default)]
    #[validate(range(min = 0, max = 1_000_000_000))]
    pub price_cents: Option<i64>,
}

impl From<VariantUpdateRequest> for VariantChanges {
    fn from(request: VariantUpdateRequest) -> Self {
        Self {
            name: request.name,
            price_cents: request.price_cents,
        }
    }
}

/// Variant listing filters: none yet; `limit`, `after` and `direction` come from
/// `wernyx::pagination::ListQuery`.
#[wernyx::dto]
#[derive(Debug, Deserialize, IntoParams, JsonSchema, Validate)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub struct ListVariantsFilters {}

impl From<ListVariantsFilters> for VariantFilters {
    fn from(_: ListVariantsFilters) -> Self {
        Self {}
    }
}

#[cfg(test)]
#[path = "variants_tests.rs"]
mod tests;
