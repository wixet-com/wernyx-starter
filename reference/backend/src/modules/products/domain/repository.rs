use std::future::Future;

use wernyx_resource::{
    Owner,
    crud::{Create, CreateIn, Delete, Get, List, ListIn, Resource, Update},
};

use super::model::{NewProduct, NewVariant, Product, ProductChanges, Variant, VariantChanges};

mod pagination;
pub use pagination::{
    ProductFilters, ProductListQuery, ProductPagination, ProductPosition, ProductSort,
    VariantFilters, VariantListQuery, VariantPagination, VariantPosition, VariantSort,
};

/// The products port: the owned-resource operations of `wernyx_resource::crud`, scoped by the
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
    /// Deletes all products of the owner, and their variants, and returns how many products
    /// were deleted.
    fn delete_by_owner(&self, owner: Owner) -> impl Future<Output = anyhow::Result<u64>> + Send;
}

/// The variants port: listed and created under one of the owner's products (`None` when the
/// product is missing or another owner's), read, changed and deleted by their own id.
pub trait VariantRepository:
    Resource<Item = Variant>
    + CreateIn<New = NewVariant>
    + ListIn<Pagination = VariantPagination, Filters = VariantFilters>
    + Get
    + Update<Changes = VariantChanges>
    + Delete
{
}

impl<R> VariantRepository for R where
    R: Resource<Item = Variant>
        + CreateIn<New = NewVariant>
        + ListIn<Pagination = VariantPagination, Filters = VariantFilters>
        + Get
        + Update<Changes = VariantChanges>
        + Delete
{
}
