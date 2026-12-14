use std::future::Future;

use wernyx_resource::{
    Owner,
    crud::{Create, Delete, Get, List, Resource, Update},
};

use super::model::{NewNote, Note, NoteChanges};

mod pagination;
pub use pagination::{NoteFilters, NoteListQuery, NotePagination, NotePosition, NoteSort};

/// The notes port: the owned-resource operations of `wernyx_resource::crud`, scoped by the owner
/// in SQL, and what other modules need for the account.
pub trait NoteRepository:
    Resource<Item = Note>
    + Create<New = NewNote>
    + Get
    + Update<Changes = NoteChanges>
    + Delete
    + List<Pagination = NotePagination, Filters = NoteFilters>
{
    /// Deletes all notes of the owner and returns how many were deleted.
    fn delete_by_owner(&self, owner: Owner) -> impl Future<Output = anyhow::Result<u64>> + Send;
}
