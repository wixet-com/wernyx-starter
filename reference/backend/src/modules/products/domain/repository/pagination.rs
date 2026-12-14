//! Closed contract of the fields exposed in the product listing.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::super::model::{Product, Variant};
use wernyx_resource::{Scoped, ScopedIn};

/// The client's filters. The owner is not one: `Crud::list` scopes them with the
/// authenticated owner, and the cursor is bound to both.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProductFilters {
    pub name: Option<String>,
}

wernyx::keyset! {
    /// Products by id (the default) or by name.
    pub ProductPagination {
        row: Product,
        resource: "products",
        filters: Scoped<ProductFilters>,
        id: Uuid,
        sort: { name: String },
    }
}

/// The client's filters of a product's variants: none yet. The owner and the product are not
/// filters: `Crud::list_in` scopes the listing with both, and the cursor is bound to them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariantFilters {}

wernyx::keyset! {
    /// A product's variants by id.
    pub VariantPagination {
        row: Variant,
        resource: "product_variants",
        filters: ScopedIn<VariantFilters>,
        id: Uuid,
    }
}
