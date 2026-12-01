use std::future::Future;

use uuid::Uuid;

use super::model::{NewUser, User, UserRecord};

mod pagination;
pub use pagination::{UserFilters, UserListQuery, UserPosition, UserSort};

/// Resultado de borrar un usuario.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserDeletion {
    Deleted,
    NotFound,
    /// Otro módulo aún tiene filas que lo referencian (una FK `ON DELETE RESTRICT`).
    InUse,
}

pub trait UserRepository: Clone + Send + Sync + 'static {
    fn find_by_id(&self, id: Uuid) -> impl Future<Output = anyhow::Result<Option<User>>> + Send;
    fn list(
        &self,
        query: &UserListQuery,
    ) -> impl Future<Output = anyhow::Result<Vec<UserRecord>>> + Send;
    fn create(&self, user: &NewUser) -> impl Future<Output = anyhow::Result<()>> + Send;
    fn delete(&self, id: Uuid) -> impl Future<Output = anyhow::Result<UserDeletion>> + Send;
}
