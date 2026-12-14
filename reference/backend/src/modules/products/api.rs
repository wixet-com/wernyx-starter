//! Public interface of `products`: the only part other modules may import from it (see the
//! inter-module rules in AGENTS.md). Only its own SQL reads and writes the products table.
//!
//! The owner is an `Owner`, which only the authenticated user produces: a value sent by the
//! client cannot become one.

use std::future::Future;

use wernyx::{application::ApplicationError, pagination::CursorSigner};
use wernyx_resource::{Owner, crud::Crud};

use super::{application::UseCases, domain::repository::ProductRepository};

/// `products` operations that other modules may use.
pub trait Products: Clone + Send + Sync + 'static {
    /// Number of products of the owner.
    fn count_owned(
        &self,
        owner: Owner,
    ) -> impl Future<Output = Result<i64, ApplicationError>> + Send;
    /// Deletes all products of the owner and returns how many were deleted. Idempotent.
    fn delete_all_owned(
        &self,
        owner: Owner,
    ) -> impl Future<Output = Result<u64, ApplicationError>> + Send;
}

impl<R: ProductRepository> Products for UseCases<R> {
    fn count_owned(
        &self,
        owner: Owner,
    ) -> impl Future<Output = Result<i64, ApplicationError>> + Send {
        UseCases::count_owned(self, owner)
    }

    fn delete_all_owned(
        &self,
        owner: Owner,
    ) -> impl Future<Output = Result<u64, ApplicationError>> + Send {
        UseCases::delete_all_owned(self, owner)
    }
}

/// Implementation of [`Products`] over a repository; built by bootstrap.
pub fn service(repository: impl ProductRepository, signer: CursorSigner) -> impl Products {
    UseCases::new(Crud::new(repository, signer))
}
