use schemars::JsonSchema;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

/// A user, as `GET /users/{id}`, `POST /users` and the listing return it.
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

/// The user's profile: one per user, created with it (`GET /me/profile`).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema, JsonSchema)]
pub struct Profile {
    /// Free text about the user; empty when they wrote none.
    pub bio: String,
    pub language: Language,
}

/// The language the user reads the application in.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize, ToSchema, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Es,
}

impl Language {
    /// The stored value: `profiles.language`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
        }
    }
}

impl std::str::FromStr for Language {
    type Err = anyhow::Error;

    fn from_str(value: &str) -> anyhow::Result<Self> {
        match value {
            "en" => Ok(Self::En),
            "es" => Ok(Self::Es),
            _ => anyhow::bail!("unknown stored language"),
        }
    }
}

/// Changes to the profile, already validated; `None` keeps the value.
#[derive(Debug)]
pub struct ProfileChanges {
    pub bio: Option<String>,
    pub language: Option<Language>,
}
