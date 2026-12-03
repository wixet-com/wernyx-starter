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
        (status = 200, description = "Profile of the authenticated user and number of owned products", body = AccountSummary),
        (status = 401, description = "No valid authenticated identity", body = ApiErrorResponse),
        (status = 403, description = "The identity has no linked local user", body = ApiErrorResponse),
        (status = 500, description = "Persistence error", body = ApiErrorResponse),
        (status = 503, description = "Authentication provider unavailable", body = ApiErrorResponse)
    ),
    tag = "Account"
)]
pub async fn handler<U: Users, P: Products>(
    State(use_cases): State<UseCases<U, P>>,
    CurrentUser(user): CurrentUser<AppUser>,
) -> Result<Json<AccountSummary>, ApiError> {
    Ok(Json(use_cases.account_summary((*user).clone()).await?))
}
