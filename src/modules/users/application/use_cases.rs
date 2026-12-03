use uuid::Uuid;

use super::super::domain::repository::{UserDeletion, UserFilters, UserSort};
use super::super::domain::{
    model::{AppUser, NewUser, User, UserRecord},
    repository::{UserListQuery, UserRepository},
};
use wx_api::{
    application::ApplicationError,
    pagination::{CursorPage, CursorSigner, SortDirection},
};

#[derive(Debug, Clone)]
pub struct ListUsersInput {
    pub limit: u16,
    pub sort: UserSort,
    pub direction: SortDirection,
    pub filters: UserFilters,
    pub after: Option<String>,
}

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

    pub async fn get_user(&self, id: Uuid) -> Result<User, ApplicationError> {
        self.repository
            .find_by_id(id)
            .await?
            .ok_or(ApplicationError::NotFound)
    }

    pub async fn list_users(
        &self,
        input: ListUsersInput,
    ) -> Result<CursorPage<UserRecord>, ApplicationError> {
        let query = UserListQuery::new(
            input.limit,
            input.sort,
            input.direction,
            input.filters,
            input.after.as_deref(),
            &self.signer,
        )?;
        let rows = self.repository.list(&query).await?;
        Ok(query.into_page(rows, &self.signer)?)
    }

    pub async fn create_user(&self, user: NewUser) -> Result<(), ApplicationError> {
        self.repository.create(&user).await?;
        Ok(())
    }

    /// Does not cascade to other modules' data: a user that still has data there conflicts
    /// with the stored state. Full account deletion is the `account` process.
    pub async fn delete_user(&self, id: Uuid) -> Result<(), ApplicationError> {
        match self.repository.delete(id).await? {
            UserDeletion::Deleted => Ok(()),
            UserDeletion::NotFound => Err(ApplicationError::NotFound),
            UserDeletion::InUse => Err(ApplicationError::Conflict {
                code: "user_in_use",
                message: "The user has associated data and cannot be deleted",
            }),
        }
    }

    pub fn me(&self, user: AppUser) -> AppUser {
        user
    }
}
