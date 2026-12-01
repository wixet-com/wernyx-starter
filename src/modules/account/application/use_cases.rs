use uuid::Uuid;
use wx_api::application::ApplicationError;

use super::super::domain::model::AccountSummary;
use crate::modules::{
    products::api::Products,
    users::api::{AppUser, Users},
};

/// Operaciones sobre la cuenta autenticada. Recibe las interfaces públicas de los módulos
/// que coordina, nunca sus repositorios: cada módulo sigue aplicando sus propias reglas.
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

    /// Baja de la cuenta autenticada y de sus productos. `user_id` es el UUID local
    /// hidratado, nunca un valor enviado por el cliente.
    ///
    /// Son dos pasos, cada uno atómico en su módulo, pero no entre sí. El orden lo hace
    /// seguro: si falla tras borrar los productos, el usuario sigue existiendo y repetir la
    /// baja la termina. Si se crea un producto entre los dos pasos, la FK impide borrar el
    /// usuario (`409 user_in_use`) y también basta con repetir. Borrar la fila local no
    /// revoca la identidad externa: un acceso posterior con perfil suficiente la recrea.
    pub async fn delete_account(&self, user_id: Uuid) -> Result<(), ApplicationError> {
        self.products.delete_all_owned(user_id).await?;
        self.users.delete_user(user_id).await
    }
}
