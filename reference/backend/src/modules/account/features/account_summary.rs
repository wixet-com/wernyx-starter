use wernyx::axum::{Json, extract::State};

use super::super::{application::UseCases, domain::model::AccountSummary};
use crate::modules::{
    products::api::Products,
    users::api::{AppUser, Users},
};
use wernyx::{auth::CurrentUser, http::ApiError};

#[wernyx::endpoint]
#[utoipa::path(
    get,
    path = "/me/summary",
    responses(
        (status = 200, description = "Profile of the authenticated user and number of owned products", body = AccountSummary)
    ),
    tag = "Account"
)]
pub async fn handler<U: Users, P: Products>(
    State(use_cases): State<UseCases<U, P>>,
    CurrentUser(user): CurrentUser<AppUser>,
) -> Result<Json<AccountSummary>, ApiError> {
    Ok(Json(use_cases.account_summary((*user).clone()).await?))
}
