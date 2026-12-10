use std::future::Future;

use uuid::Uuid;

/// Result of deleting a user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserDeletion {
    Deleted,
    NotFound,
    /// Another module still has rows referencing it (an `ON DELETE RESTRICT` FK).
    InUse,
}

/// The users port. The local user is provisioned and loaded by the resolver
/// (`infrastructure::PostgresUserRepository`, `wx_api::auth::UserResolver`).
pub trait UserRepository: Clone + Send + Sync + 'static {
    fn delete(&self, id: Uuid) -> impl Future<Output = anyhow::Result<UserDeletion>> + Send;
}
