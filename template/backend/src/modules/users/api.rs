//! Public interface of `users`: the only thing other modules may import from it (see the
//! inter-module rules in AGENTS.md). Its methods are use cases of this module, with the
//! same rules; only its own SQL reads and writes the user tables.

use std::future::Future;

use uuid::Uuid;
use wernyx::application::{ApplicationError, ConflictCode};
use wernyx_resource::Owner;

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

/// Data a module keeps for each user: rows that reference `users` and prevent deleting it
/// ([`UserInUse`]). `DELETE /me` deletes it before the user. Bootstrap passes every such module
/// to `account` at once, as a tuple deleted in order; `()` when there is none.
pub trait OwnedData: Clone + Send + Sync + 'static {
    /// Deletes all the owner's data in this module. Idempotent: repeating it after a failure
    /// completes it.
    fn delete_all_owned(
        &self,
        owner: Owner,
    ) -> impl Future<Output = Result<(), ApplicationError>> + Send;
}

impl OwnedData for () {
    async fn delete_all_owned(&self, _owner: Owner) -> Result<(), ApplicationError> {
        Ok(())
    }
}

/// A tuple of modules deletes each one's data in order and stops at the first error.
macro_rules! owned_data_in_order {
    ($($module:ident),+) => {
        impl<$($module: OwnedData),+> OwnedData for ($($module,)+) {
            #[allow(non_snake_case)]
            async fn delete_all_owned(&self, owner: Owner) -> Result<(), ApplicationError> {
                let ($($module,)+) = self;
                $($module.delete_all_owned(owner).await?;)+
                Ok(())
            }
        }
    };
}

owned_data_in_order!(A, B);
owned_data_in_order!(A, B, C);
owned_data_in_order!(A, B, C, D);
owned_data_in_order!(A, B, C, D, E);
owned_data_in_order!(A, B, C, D, E, F);
owned_data_in_order!(A, B, C, D, E, F, G);
owned_data_in_order!(A, B, C, D, E, F, G, H);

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
pub fn service(repository: impl UserRepository) -> impl Users {
    UseCases::new(repository)
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;

    /// A module that records its deletion in a shared log and may fail.
    #[derive(Clone)]
    struct Module {
        name: &'static str,
        fails: bool,
        log: Arc<Mutex<Vec<&'static str>>>,
    }

    impl OwnedData for Module {
        async fn delete_all_owned(&self, _owner: Owner) -> Result<(), ApplicationError> {
            self.log.lock().unwrap().push(self.name);
            if self.fails {
                return Err(ApplicationError::Internal(wernyx::anyhow::anyhow!(
                    "unavailable"
                )));
            }
            Ok(())
        }
    }

    #[tokio::test]
    async fn a_tuple_deletes_in_order_and_stops_at_the_first_error() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let module = |name, fails| Module {
            name,
            fails,
            log: log.clone(),
        };
        let owner = Owner::of(&AppUser {
            id: Uuid::from_u128(1),
            email: "owner@example.test".into(),
            first_name: "Owner".into(),
            last_name: String::new(),
        });

        let all = (module("a", false), module("b", false), module("c", false));
        all.delete_all_owned(owner).await.unwrap();
        assert_eq!(*log.lock().unwrap(), ["a", "b", "c"]);

        log.lock().unwrap().clear();
        let failing = (module("a", false), module("b", true), module("c", false));
        assert!(failing.delete_all_owned(owner).await.is_err());
        assert_eq!(*log.lock().unwrap(), ["a", "b"], "c is not reached");

        ().delete_all_owned(owner).await.unwrap();
    }
}
