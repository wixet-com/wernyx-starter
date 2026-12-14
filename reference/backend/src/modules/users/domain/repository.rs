use std::future::Future;

use uuid::Uuid;
use wernyx_resource::{crud::Resource, singular};

use super::model::{NewUser, Profile, ProfileChanges, UserRecord};

mod pagination;
pub use pagination::{UserFilters, UserListQuery, UserPosition, UserSort};

/// Result of deleting a user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserDeletion {
    Deleted,
    NotFound,
    /// Another module still has rows referencing it (an `ON DELETE RESTRICT` FK).
    InUse,
}

pub trait UserRepository: Clone + Send + Sync + 'static {
    fn find_by_id(
        &self,
        id: Uuid,
    ) -> impl Future<Output = anyhow::Result<Option<UserRecord>>> + Send;
    fn list(
        &self,
        query: &UserListQuery,
    ) -> impl Future<Output = anyhow::Result<Vec<UserRecord>>> + Send;
    fn create(&self, user: &NewUser) -> impl Future<Output = anyhow::Result<UserRecord>> + Send;
    fn delete(&self, id: Uuid) -> impl Future<Output = anyhow::Result<UserDeletion>> + Send;
}

/// The profile port: a singular resource of `wernyx_resource`, read and changed by its owner. It is
/// created with the user (`UserRepository::create` and the resolver's provisioning).
pub trait ProfileRepository:
    Resource<Item = Profile> + singular::Get + singular::Update<Changes = ProfileChanges>
{
}

impl<T> ProfileRepository for T where
    T: Resource<Item = Profile> + singular::Get + singular::Update<Changes = ProfileChanges>
{
}
