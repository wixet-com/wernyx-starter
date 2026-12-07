use std::sync::Arc;

use schemars::JsonSchema;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

use super::super::domain::{
    model::{Product, ProductChanges},
    repository::ProductRepository,
};
use crate::modules::users::api::AppUser;
use wx_api::{application::ApplicationError, input::trim_some};
use wx_resource::{Owner, crud::Crud};

/// Fields to change; a field left out keeps its value.
#[wx_api::dto]
#[derive(Debug, Deserialize, ToSchema, JsonSchema, Validate)]
#[serde(deny_unknown_fields)]
pub struct ProductUpdateRequest {
    #[serde(default, deserialize_with = "trim_some")]
    #[validate(length(min = 1, max = 100), non_control_character)]
    #[schema(example = "Keyboard")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "trim_some")]
    #[validate(length(min = 1, max = 2000), non_control_character)]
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

/// Changes the name or the description of one of the authenticated user's products.
///
/// Fields left out keep their value; repeating the same change has no further effect. Returns
/// the product after the change. A missing product and another user's product both answer
/// `not_found`.
#[wx_resource::operation(
    http(
        patch = "/products/{id}",
        tag = "Products",
        response = "Product updated",
        not_found = "Product not found"
    ),
    mcp(idempotent)
)]
pub async fn update_product<R: ProductRepository>(
    crud: Crud<R>,
    user: Arc<AppUser>,
    id: Uuid,
    changes: ProductUpdateRequest,
) -> Result<Product, ApplicationError> {
    crud.update(Owner::of(&*user), id, ProductChanges::from(changes))
        .await
}
