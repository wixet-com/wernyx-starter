use serde::Serialize;
use utoipa::ToSchema;

use crate::modules::users::api::AppUser;

/// Resumen de la cuenta autenticada (`GET /me/summary`): el perfil de `users` y el recuento
/// de `products`, cada uno obtenido de la interfaz pública de su módulo.
#[derive(Debug, Serialize, ToSchema)]
pub struct AccountSummary {
    pub user: AppUser,
    pub product_count: i64,
}
