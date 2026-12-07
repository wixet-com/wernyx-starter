use std::sync::Arc;

use super::super::domain::repository::ProductRepository;
use crate::modules::users::api::AppUser;
use uuid::Uuid;
use wx_api::application::ApplicationError;
use wx_resource::{Owner, crud::Crud};

/// Deletes one of the authenticated user's products by id.
///
/// A missing product and another user's product both answer `not_found`.
#[wx_resource::operation(
    http(
        delete = "/products/{id}",
        tag = "Products",
        response = "Product deleted",
        not_found = "Product not found"
    ),
    mcp
)]
pub async fn delete_product<R: ProductRepository>(
    crud: Crud<R>,
    user: Arc<AppUser>,
    id: Uuid,
) -> Result<(), ApplicationError> {
    crud.delete(Owner::of(&*user), id).await
}
