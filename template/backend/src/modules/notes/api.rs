//! Public interface of `notes`: the only part other modules may import from it (see the
//! inter-module rules in AGENTS.md). Only its own SQL reads and writes the notes table.
//!
//! The owner is an `Owner`, which only the authenticated user produces: a value sent by the
//! client cannot become one.

use wernyx::{application::ApplicationError, pagination::CursorSigner};
use wernyx_resource::{Owner, crud::Crud};

use super::{application::UseCases, domain::repository::NoteRepository};
use crate::modules::users::api::OwnedData;

/// The notes are data of their owner: `DELETE /me` deletes them before the user.
impl<R: NoteRepository> OwnedData for UseCases<R> {
    async fn delete_all_owned(&self, owner: Owner) -> Result<(), ApplicationError> {
        UseCases::delete_all_owned(self, owner).await.map(|_| ())
    }
}

/// What other modules may use of `notes`; built by bootstrap.
pub fn service(repository: impl NoteRepository, signer: CursorSigner) -> impl OwnedData {
    UseCases::new(Crud::new(repository, signer))
}
