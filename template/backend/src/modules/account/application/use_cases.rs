use wernyx::application::ApplicationError;
use wernyx_resource::Owner;

use crate::modules::users::api::{OwnedData, Users};

/// Operations on the authenticated account. Receives the public interfaces of the modules it
/// coordinates, never their repositories: each module keeps applying its own rules. `owned` is
/// every module with data of the user, as bootstrap lists them (a tuple for several).
#[derive(Clone)]
pub struct UseCases<U, D> {
    users: U,
    owned: D,
}

impl<U: Users, D: OwnedData> UseCases<U, D> {
    pub fn new(users: U, owned: D) -> Self {
        Self { users, owned }
    }

    /// Deletes the authenticated account and its data in every module. The owner comes from
    /// the authenticated user, never from a value sent by the client.
    ///
    /// Each step is atomic within its module, but the steps are not atomic together. The order
    /// makes it safe: if it fails after deleting some data, the user still exists and
    /// repeating the deletion completes it. If data is created between the steps, the FK
    /// prevents deleting the user (`409 user_in_use`) and repeating is again enough. Deleting
    /// the local row does not revoke the external identity: a later access with a sufficient
    /// profile recreates it.
    pub async fn delete_account(&self, owner: Owner) -> Result<(), ApplicationError> {
        self.owned.delete_all_owned(owner).await?;
        self.users.delete_user(owner.id()).await
    }
}
