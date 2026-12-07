use std::sync::Arc;

use uuid::Uuid;

use super::super::domain::{model::Product, repository::ProductRepository};
use crate::modules::users::api::AppUser;
use wx_api::application::ApplicationError;
use wx_resource::{Owner, crud::Crud};

/// Returns one of the authenticated user's products by id.
///
/// A missing product and another user's product both answer `not_found`.
#[wx_resource::operation(
    http(
        get = "/products/{id}",
        tag = "Products",
        response = "Owned product",
        not_found = "Product not found"
    ),
    mcp
)]
pub async fn get_product<R: ProductRepository>(
    crud: Crud<R>,
    user: Arc<AppUser>,
    id: Uuid,
) -> Result<Product, ApplicationError> {
    crud.get(Owner::of(&*user), id).await
}
