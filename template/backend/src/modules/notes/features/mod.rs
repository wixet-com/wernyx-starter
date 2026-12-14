//! The notes operations, declared once with `resource!`, which generates `list_notes`,
//! `get_note`, `create_note`, `update_note` and `delete_note`, REST and MCP. An operation with
//! rules of its own is a `#[wernyx_resource::operation]` module here, listed in `custom` (see
//! `duplicate_product` in the reference application).

mod requests;

pub use requests::{ListNotesFilters, NoteCreateRequest, NoteUpdateRequest};

use super::{
    domain::{
        model::Note,
        repository::{NotePagination, NoteRepository},
    },
    router::NotesState,
};
use crate::modules::users::api::AppUser;

wernyx_resource::resource! {
    /// The authenticated user's notes, through REST and MCP.
    pub Notes<R: NoteRepository>: Note {
        path: "/notes",
        user: AppUser,
        state: NotesState<R>,
        operations: [
            /// Lists the authenticated user's notes, optionally filtered by part of the title.
            ///
            /// Returns one page; pass its `next_cursor` as `after`, with the same filters and order, to get
            /// the next one.
            list(ListNotesFilters, pagination = NotePagination),
            get,
            create(NoteCreateRequest),
            update(NoteUpdateRequest),
            delete,
        ],
    }
}
