use std::sync::Arc;

use schemars::JsonSchema;
use serde::Deserialize;
use utoipa::ToSchema;
use validator::Validate;

use super::super::domain::{
    model::{NewProduct, Product},
    repository::ProductRepository,
};
use crate::modules::users::api::AppUser;
use wx_api::{application::ApplicationError, input::trim};
use wx_resource::{Owner, crud::Crud};

#[wx_api::dto]
#[derive(Debug, Deserialize, ToSchema, JsonSchema, Validate)]
#[serde(deny_unknown_fields)]
pub struct ProductCreateRequest {
    #[serde(deserialize_with = "trim")]
    #[validate(length(min = 1, max = 100), non_control_character)]
    #[schema(example = "Keyboard")]
    pub name: String,
    #[serde(deserialize_with = "trim")]
    #[validate(length(min = 1, max = 2000), non_control_character)]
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

/// Creates a product owned by the authenticated user and returns it with its id.
#[wx_resource::operation(
    http(post = "/products", tag = "Products", response = "Product created"),
    mcp(additive)
)]
pub async fn create_product<R: ProductRepository>(
    crud: Crud<R>,
    user: Arc<AppUser>,
    request: ProductCreateRequest,
) -> Result<Product, ApplicationError> {
    crud.create(Owner::of(&*user), NewProduct::from(request))
        .await
}
