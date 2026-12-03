//! Public interface of `products`: the only part other modules may import from it (see the
//! inter-module rules in AGENTS.md). Only its own SQL reads and writes the products table.
//!
//! `owner_id` is always a trusted identity resolved by the caller (the local UUID of the
//! authenticated user), never a value sent by the client.

use std::future::Future;

use uuid::Uuid;
use wx_api::{application::ApplicationError, pagination::CursorSigner};

use super::{application::UseCases, domain::repository::ProductRepository};

/// `products` operations that other modules may use.
pub trait Products: Clone + Send + Sync + 'static {
    /// Number of products of the owner.
    fn count_owned(
        &self,
        owner_id: Uuid,
    ) -> impl Future<Output = Result<i64, ApplicationError>> + Send;
    /// Deletes all products of the owner and returns how many were deleted. Idempotent.
    fn delete_all_owned(
        &self,
        owner_id: Uuid,
    ) -> impl Future<Output = Result<u64, ApplicationError>> + Send;
}

impl<R: ProductRepository> Products for UseCases<R> {
    fn count_owned(
        &self,
        owner_id: Uuid,
    ) -> impl Future<Output = Result<i64, ApplicationError>> + Send {
        UseCases::count_owned(self, owner_id)
    }

    fn delete_all_owned(
        &self,
        owner_id: Uuid,
    ) -> impl Future<Output = Result<u64, ApplicationError>> + Send {
        UseCases::delete_all_owned(self, owner_id)
    }
}

/// Implementation of [`Products`] over a repository; built by bootstrap.
pub fn service(repository: impl ProductRepository, signer: CursorSigner) -> impl Products {
    UseCases::new(repository, signer)
}
