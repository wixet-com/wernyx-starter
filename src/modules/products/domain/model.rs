use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, ToSchema)]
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
