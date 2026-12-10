use schemars::JsonSchema;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

/// Hydrated local user. Independent of claims, JWT, and business ACLs. Also the output of
/// `/me` and of the MCP tool `whoami`.
#[derive(Debug, Clone, Serialize, ToSchema, JsonSchema)]
pub struct AppUser {
    pub id: Uuid,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
}

impl wx_api::auth::AuthenticatedUser for AppUser {
    fn id(&self) -> Uuid {
        self.id
    }
    fn email(&self) -> &str {
        &self.email
    }
}
