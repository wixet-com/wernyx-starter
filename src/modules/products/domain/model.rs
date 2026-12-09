use schemars::JsonSchema;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, ToSchema, JsonSchema)]
pub struct Product {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub description: String,
}

/// Data already normalized and validated at the HTTP boundary.
#[derive(Debug)]
pub struct NewProduct {
    pub name: String,
    pub description: String,
}

/// Fields to change in a product, already validated; `None` keeps the current value.
#[derive(Debug, Default)]
pub struct ProductChanges {
    pub name: Option<String>,
    pub description: Option<String>,
}

/// A variant of one of the user's products (a size, a colour). Its owner is its product's.
#[derive(Debug, Clone, Serialize, ToSchema, JsonSchema)]
pub struct Variant {
    pub id: Uuid,
    pub product_id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    /// Price in cents, never negative.
    pub price_cents: i64,
}

/// Data already normalized and validated at the HTTP boundary.
#[derive(Debug)]
pub struct NewVariant {
    pub name: String,
    pub price_cents: i64,
}

/// Fields to change in a variant, already validated; `None` keeps the current value.
#[derive(Debug, Default)]
pub struct VariantChanges {
    pub name: Option<String>,
    pub price_cents: Option<i64>,
}
