use uuid::Uuid;
use wx_resource::{Owner, crud::Crud};

use super::super::domain::model::Product;
use super::super::domain::repository::{ProductFilters, ProductRepository, ProductSort};
use wx_api::{
    application::ApplicationError,
    pagination::{CursorPage, PageRequest},
};

/// Product operations. Creating, reading, changing, deleting, and listing one's own products
/// are the owned-resource use cases of [`Crud`], which the generated operations call; the
/// methods here are the rules beyond ownership.
#[derive(Clone)]
pub struct UseCases<R> {
    crud: Crud<R>,
}

impl<R: ProductRepository> UseCases<R> {
    /// The rules beyond ownership, over the same `Crud` the operations use.
    pub fn new(crud: Crud<R>) -> Self {
        Self { crud }
    }

    /// `GET /users/{id}/products`: the parent in the path must be the owner, checked before
    /// reaching the repository; another one is `NotFound`.
    pub async fn list_user_products(
        &self,
        owner: Owner,
        parent_id: Uuid,
        page: PageRequest<ProductSort>,
        filters: ProductFilters,
    ) -> Result<CursorPage<Product>, ApplicationError> {
        if owner.id() != parent_id {
            return Err(ApplicationError::NotFound);
        }
        self.crud.list(owner, page, filters).await
    }

    /// Number of products of the owner. Used by other modules through `api::Products`.
    pub async fn count_owned(&self, owner: Owner) -> Result<i64, ApplicationError> {
        Ok(self.crud.repository().count_by_owner(owner).await?)
    }

    /// Deletes all products of the owner. Idempotent: with no products it deletes nothing.
    pub async fn delete_all_owned(&self, owner: Owner) -> Result<u64, ApplicationError> {
        Ok(self.crud.repository().delete_by_owner(owner).await?)
    }
}
