//! Interfaz pública de `users`: lo único que otros módulos pueden importar de él (ver
//! «Entre módulos» en AGENTS.md). Sus métodos son casos de uso de este módulo, con sus
//! mismas reglas; las tablas de usuarios solo las lee y escribe su propio SQL.

use std::future::Future;

use uuid::Uuid;
use wx_api::{application::ApplicationError, pagination::CursorSigner};

use super::{application::UseCases, domain::repository::UserRepository};

/// Usuario local autenticado: lo hidratan `CurrentUser` y MCP en cualquier módulo.
pub use super::domain::model::AppUser;

/// Operaciones de `users` que otros módulos pueden usar.
pub trait Users: Clone + Send + Sync + 'static {
    /// Borra el usuario. `NotFound` si no existe; `Conflict { code: "user_in_use" }` si otro
    /// módulo aún tiene datos suyos, que quien coordina la baja debe borrar antes.
    fn delete_user(&self, id: Uuid) -> impl Future<Output = Result<(), ApplicationError>> + Send;
}

impl<R: UserRepository> Users for UseCases<R> {
    fn delete_user(&self, id: Uuid) -> impl Future<Output = Result<(), ApplicationError>> + Send {
        UseCases::delete_user(self, id)
    }
}

/// Implementación de [`Users`] sobre un repositorio; la construye bootstrap.
pub fn service(repository: impl UserRepository, signer: CursorSigner) -> impl Users {
    UseCases::new(repository, signer)
}
