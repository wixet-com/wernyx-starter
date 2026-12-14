use std::sync::Arc;

use uuid::Uuid;

use super::super::{
    application::UseCases,
    domain::{model::Product, repository::ProductRepository},
};
use crate::modules::users::api::AppUser;
use wernyx::application::ApplicationError;
use wernyx_resource::Owner;

/// Creates a copy of one of the authenticated user's products, with the same name and
/// description, and returns the copy with its own id.
///
/// A missing product and another user's product both answer `not_found`.
#[wernyx_resource::operation(
    http(
        post = "/products/{id}/duplicate",
        tag = "Products",
        response = "Copy created",
        not_found = "Product not found"
    ),
    mcp(additive)
)]
pub async fn duplicate_product<R: ProductRepository>(
    use_cases: UseCases<R>,
    user: Arc<AppUser>,
    id: Uuid,
) -> Result<Product, ApplicationError> {
    use_cases.duplicate(Owner::of(&*user), id).await
}
