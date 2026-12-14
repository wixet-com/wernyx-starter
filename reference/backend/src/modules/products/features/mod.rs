//! The products operations: the CRUD is declared once with `resource!`, which generates
//! `list_products`, `get_product`, `create_product`, `update_product` and `delete_product`;
//! the modules below are the operations with rules of their own, and `variants`, the products'
//! variants.

pub mod duplicate_product;
pub mod list_user_products;
mod requests;
pub mod variants;

pub use requests::{
    ListProductsFilters, ListProductsRequest, ProductCreateRequest, ProductUpdateRequest,
};

use super::{
    domain::{
        model::Product,
        repository::{ProductPagination, ProductRepository},
    },
    router::ProductsState,
};
use crate::modules::users::api::AppUser;

wernyx_resource::resource! {
    /// The authenticated user's products, through REST and MCP.
    pub Products<R: ProductRepository>: Product {
        path: "/products",
        user: AppUser,
        state: ProductsState<R>,
        operations: [
            /// Lists the authenticated user's products, optionally filtered by part of the name.
            ///
            /// Returns one page; pass its `next_cursor` as `after`, with the same filters and order, to get
            /// the next one.
            list(ListProductsFilters, pagination = ProductPagination),
            get,
            create(ProductCreateRequest),
            /// Changes the name or the description of one of the authenticated user's products.
            ///
            /// Fields left out keep their value; repeating the same change has no further effect. Returns
            /// the product after the change. A missing product and another user's product both answer
            /// `not_found`.
            update(ProductUpdateRequest),
            /// Deletes one of the authenticated user's products by id.
            ///
            /// A missing product and another user's product both answer `not_found`. A product with
            /// variants answers `in_use`; delete its variants first.
            delete(in_use),
        ],
        custom: [duplicate_product<R>, list_user_products<R>],
    }
}
