use wx_api::axum::{Json, extract::State};

use super::super::{application::UseCases, domain::model::AccountSummary};
use crate::modules::{
    products::api::Products,
    users::api::{AppUser, Users},
};
use wx_api::{
    auth::CurrentUser,
    http::{ApiError, ApiErrorResponse},
};

#[utoipa::path(
    get,
    path = "/me/summary",
    security(("bearerAuth" = [])),
    responses(
        (status = 200, description = "Perfil del usuario autenticado y número de productos propios", body = AccountSummary),
        (status = 401, description = "No hay identidad autenticada válida", body = ApiErrorResponse),
        (status = 403, description = "La identidad no tiene usuario local vinculado", body = ApiErrorResponse),
        (status = 500, description = "Error de persistencia", body = ApiErrorResponse),
        (status = 503, description = "Proveedor de autenticación no disponible", body = ApiErrorResponse)
    ),
    tag = "Account"
)]
pub async fn handler<U: Users, P: Products>(
    State(use_cases): State<UseCases<U, P>>,
    CurrentUser(user): CurrentUser<AppUser>,
) -> Result<Json<AccountSummary>, ApiError> {
    Ok(Json(use_cases.account_summary((*user).clone()).await?))
}
