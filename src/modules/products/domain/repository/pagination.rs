//! Closed contract of the fields exposed in the product listing.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::super::model::Product;
use wx_resource::Scoped;

/// The client's filters. The owner is not one: `Crud::list` scopes them with the
/// authenticated owner, and the cursor is bound to both.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProductFilters {
    pub name: Option<String>,
}

wx_api::keyset! {
    /// Products by id (the default) or by name.
    pub ProductPagination {
        row: Product,
        resource: "products",
        filters: Scoped<ProductFilters>,
        id: Uuid,
        sort: { name: String },
    }
}
