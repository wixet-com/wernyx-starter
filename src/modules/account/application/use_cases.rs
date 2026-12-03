use uuid::Uuid;
use wx_api::application::ApplicationError;

use super::super::domain::model::AccountSummary;
use crate::modules::{
    products::api::Products,
    users::api::{AppUser, Users},
};

/// Operations on the authenticated account. Receives the public interfaces of the modules it
/// coordinates, never their repositories: each module keeps applying its own rules.
#[derive(Clone)]
pub struct UseCases<U, P> {
    users: U,
    products: P,
}

impl<U: Users, P: Products> UseCases<U, P> {
    pub fn new(users: U, products: P) -> Self {
        Self { users, products }
    }

    pub async fn account_summary(&self, user: AppUser) -> Result<AccountSummary, ApplicationError> {
        let product_count = self.products.count_owned(user.id).await?;
        Ok(AccountSummary {
            user,
            product_count,
        })
    }

    /// Deletes the authenticated account and its products. `user_id` is the hydrated local
    /// UUID, never a value sent by the client.
    ///
    /// These are two steps, each atomic within its module, but not atomic together. The order
    /// makes it safe: if it fails after deleting the products, the user still exists and
    /// repeating the deletion completes it. If a product is created between the two steps, the
    /// FK prevents deleting the user (`409 user_in_use`) and repeating is again enough. Deleting
    /// the local row does not revoke the external identity: a later access with a sufficient
    /// profile recreates it.
    pub async fn delete_account(&self, user_id: Uuid) -> Result<(), ApplicationError> {
        self.products.delete_all_owned(user_id).await?;
        self.users.delete_user(user_id).await
    }
}
