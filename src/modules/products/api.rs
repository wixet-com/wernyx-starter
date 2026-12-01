//! Interfaz pública de `products`: lo único que otros módulos pueden importar de él (ver
//! «Entre módulos» en AGENTS.md). La tabla de productos solo la lee y escribe su propio SQL.
//!
//! `owner_id` es siempre una identidad confiable que resuelve quien llama (el UUID local
//! del usuario autenticado), nunca un valor enviado por el cliente.

use std::future::Future;

use uuid::Uuid;
use wx_api::{application::ApplicationError, pagination::CursorSigner};

use super::{application::UseCases, domain::repository::ProductRepository};

/// Operaciones de `products` que otros módulos pueden usar.
pub trait Products: Clone + Send + Sync + 'static {
    /// Número de productos del propietario.
    fn count_owned(
        &self,
        owner_id: Uuid,
    ) -> impl Future<Output = Result<i64, ApplicationError>> + Send;
    /// Borra todos los productos del propietario y devuelve cuántos borró. Idempotente.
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

/// Implementación de [`Products`] sobre un repositorio; la construye bootstrap.
pub fn service(repository: impl ProductRepository, signer: CursorSigner) -> impl Products {
    UseCases::new(repository, signer)
}
