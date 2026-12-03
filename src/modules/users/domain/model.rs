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

/// Data already normalized and validated at the input stage.
#[derive(Debug)]
pub struct NewUser {
    pub first_name: String,
    pub last_name: String,
}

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
