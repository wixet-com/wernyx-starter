//! Closed contract of the fields exposed in the note listing.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::super::model::Note;
use wernyx_resource::Scoped;

/// The client's filters. The owner is not one: `Crud::list` scopes them with the
/// authenticated owner, and the cursor is bound to both.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoteFilters {
    pub title: Option<String>,
}

wernyx::keyset! {
    /// Notes by id (the default) or by title.
    pub NotePagination {
        row: Note,
        resource: "notes",
        filters: Scoped<NoteFilters>,
        id: Uuid,
        sort: { title: String },
    }
}
