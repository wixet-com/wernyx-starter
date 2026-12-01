use schemars::JsonSchema;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, ToSchema)]
pub struct User {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct UserRecord {
    pub id: Uuid,
    pub first_name: String,
    pub last_name: String,
}

/// Datos ya normalizados y validados en la etapa de entrada.
#[derive(Debug)]
pub struct NewUser {
    pub first_name: String,
    pub last_name: String,
}

/// Usuario local hidratado. Independiente de claims, JWT y de las ACL de negocio. Es también
/// la salida de `/me` y de la tool MCP `whoami`.
#[derive(Debug, Clone, Serialize, ToSchema, JsonSchema)]
pub struct AppUser {
    pub id: Uuid,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
}

/// Resumen de la cuenta autenticada (`GET /me/summary`). `product_count` son datos de
/// `products`, pero los pide este módulo con su propio puerto y su propio SQL: un módulo
/// no llama a los casos de uso ni al repositorio de otro (ver «Entre módulos» en AGENTS.md).
#[derive(Debug, Serialize, ToSchema)]
pub struct AccountSummary {
    pub user: AppUser,
    pub product_count: i64,
}

impl wx_api::auth::AuthenticatedUser for AppUser {
    fn id(&self) -> Uuid {
        self.id
    }
    fn email(&self) -> &str {
        &self.email
    }
}
