use std::sync::Arc;

use uuid::Uuid;

use super::super::{
    application::UseCases,
    domain::{
        model::Product,
        repository::{ProductFilters, ProductRepository},
    },
};
use super::list_products::ListProductsRequest;
use crate::modules::users::api::AppUser;
use wx_api::{application::ApplicationError, pagination::CursorPage};
use wx_resource::Owner;

/// Lists the products of the user in the path, who must be the authenticated user.
///
/// The nested form of `GET /products`, with the same filters, order and cursor. Only through
/// REST: `list_products` is the tool.
#[wx_resource::operation(http(
    get = "/users/{id}/products",
    tag = "Products",
    response = "Page of products of the authenticated user given in the path",
    not_found = "The user in the path is not the authenticated user"
))]
pub async fn list_user_products<R: ProductRepository>(
    use_cases: UseCases<R>,
    user: Arc<AppUser>,
    id: Uuid,
    query: ListProductsRequest,
) -> Result<CursorPage<Product>, ApplicationError> {
    let filters = ProductFilters {
        name: query.filters.name,
    };
    use_cases
        .list_user_products(Owner::of(&*user), id, query.page, filters)
        .await
}
