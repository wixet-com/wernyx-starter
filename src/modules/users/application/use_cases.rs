use uuid::Uuid;

use super::super::api::UserInUse;
use super::super::domain::repository::{UserDeletion, UserFilters, UserSort};
use super::super::domain::{
    model::{AppUser, NewUser, UserRecord},
    repository::{UserListQuery, UserRepository},
};
use wx_api::{
    application::ApplicationError,
    pagination::{CursorPage, CursorSigner, PageRequest},
};

/// Application entrypoints for user operations; handlers cannot access the repository.
#[derive(Clone)]
pub struct UseCases<R> {
    repository: R,
    signer: CursorSigner,
}

impl<R: UserRepository> UseCases<R> {
    pub fn new(repository: R, signer: CursorSigner) -> Self {
        Self { repository, signer }
    }

    pub async fn get_user(&self, id: Uuid) -> Result<UserRecord, ApplicationError> {
        self.repository
            .find_by_id(id)
            .await?
            .ok_or(ApplicationError::NotFound)
    }

    pub async fn list_users(
        &self,
        page: PageRequest<UserSort>,
        filters: UserFilters,
    ) -> Result<CursorPage<UserRecord>, ApplicationError> {
        let query = UserListQuery::new(page, filters, &self.signer)?;
        let rows = self.repository.list(&query).await?;
        Ok(query.into_page(rows, &self.signer)?)
    }

    pub async fn create_user(&self, user: NewUser) -> Result<UserRecord, ApplicationError> {
        Ok(self.repository.create(&user).await?)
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
