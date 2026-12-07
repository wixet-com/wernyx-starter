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
