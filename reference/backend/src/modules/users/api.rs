//! Public interface of `users`: the only thing other modules may import from it (see the
//! inter-module rules in AGENTS.md). Its methods are use cases of this module, with the
//! same rules; only its own SQL reads and writes the user tables.

use std::future::Future;

use uuid::Uuid;
use wernyx::{
    application::{ApplicationError, ConflictCode},
    pagination::CursorSigner,
};

use super::{application::UseCases, domain::repository::UserRepository};

/// Authenticated local user: hydrated by `CurrentUser` and MCP in any module.
pub use super::domain::model::AppUser;

/// Operations of `users` that other modules may use.
pub trait Users: Clone + Send + Sync + 'static {
    /// Deletes the user. `NotFound` if it does not exist; [`UserInUse`] if another module still
    /// has data of the user, which the caller coordinating the account deletion must delete
    /// first.
    fn delete_user(&self, id: Uuid) -> impl Future<Output = Result<(), ApplicationError>> + Send;
}

/// `409 user_in_use`: other modules still have data of the user. Handlers that may return it,
/// here or in another module, document it with `Conflicts<UserInUse>`.
pub struct UserInUse;

impl ConflictCode for UserInUse {
    const CODE: &'static str = "user_in_use";
    const MESSAGE: &'static str = "The user has associated data and cannot be deleted";
}

impl<R: UserRepository> Users for UseCases<R> {
    fn delete_user(&self, id: Uuid) -> impl Future<Output = Result<(), ApplicationError>> + Send {
        UseCases::delete_user(self, id)
    }
}

/// Implementation of [`Users`] over a repository; built by bootstrap.
pub fn service(repository: impl UserRepository, signer: CursorSigner) -> impl Users {
    UseCases::new(repository, signer)
}
