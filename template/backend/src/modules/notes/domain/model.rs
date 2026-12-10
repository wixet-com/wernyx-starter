use schemars::JsonSchema;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, ToSchema, JsonSchema)]
pub struct Note {
    pub id: Uuid,
    pub user_id: Uuid,
    pub title: String,
    pub body: String,
}

/// Data already normalized and validated at the HTTP boundary.
#[derive(Debug)]
pub struct NewNote {
    pub title: String,
    pub body: String,
}

/// Fields to change in a note, already validated; `None` keeps the current value.
#[derive(Debug, Default)]
pub struct NoteChanges {
    pub title: Option<String>,
    pub body: Option<String>,
}
