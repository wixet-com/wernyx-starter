use std::future::Future;

use wx_resource::{
    Owner,
    crud::{Create, Delete, Get, List, Resource, Update},
};

use super::model::{NewProduct, Product, ProductChanges};

mod pagination;
pub use pagination::{
    ProductFilters, ProductListQuery, ProductPagination, ProductPosition, ProductSort,
};

/// The products port: the owned-resource operations of `wx_resource::crud`, scoped by the
/// owner in SQL, and what other modules need for the account.
pub trait ProductRepository:
    Resource<Item = Product>
    + Create<New = NewProduct>
    + Get
    + Update<Changes = ProductChanges>
    + Delete
    + List<Pagination = ProductPagination, Filters = ProductFilters>
{
    fn count_by_owner(&self, owner: Owner) -> impl Future<Output = anyhow::Result<i64>> + Send;
    /// Deletes all products of the owner and returns how many were deleted.
    fn delete_by_owner(&self, owner: Owner) -> impl Future<Output = anyhow::Result<u64>> + Send;
}
