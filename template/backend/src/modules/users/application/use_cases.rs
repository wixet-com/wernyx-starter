use uuid::Uuid;

use super::super::api::UserInUse;
use super::super::domain::{
    model::AppUser,
    repository::{UserDeletion, UserRepository},
};
use wernyx::application::ApplicationError;

/// Application entrypoints for user operations; handlers cannot access the repository.
#[derive(Clone)]
pub struct UseCases<R> {
    repository: R,
}

impl<R: UserRepository> UseCases<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    /// Does not cascade to other modules' data: a user that still has data there conflicts
    /// with the stored state. Full account deletion is the `account` process.
    pub async fn delete_user(&self, id: Uuid) -> Result<(), ApplicationError> {
        match self.repository.delete(id).await? {
            UserDeletion::Deleted => Ok(()),
            UserDeletion::NotFound => Err(ApplicationError::NotFound),
            UserDeletion::InUse => Err(UserInUse.into()),
        }
    }

    pub fn me(&self, user: AppUser) -> AppUser {
        user
    }
}
