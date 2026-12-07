use serde::Deserialize;
use utoipa::IntoParams;
use validator::Validate;
use wx_api::axum::{Json, extract::State};

use super::super::{
    application::UseCases,
    domain::{
        model::UserRecord,
        repository::{UserFilters, UserRepository, UserSort},
    },
};
use wx_api::{
    http::{ApiError, ValidatedQuery},
    input::trim_optional,
    pagination::{CursorPage, ListQuery},
};

/// User listing filters; `limit`, `after`, `sort` and `direction` come from [`ListQuery`].
#[wx_api::dto]
#[derive(Debug, Deserialize, IntoParams, Validate)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub struct ListUsersFilters {
    /// Literal, case-insensitive substring; empty means no filter. At least 3 characters: the
    /// trigram index does not help with fewer.
    #[serde(default, deserialize_with = "trim_optional")]
    #[validate(length(min = 3, max = 100))]
    pub first_name: Option<String>,
    /// Combined with first_name using AND. % and _ are literal characters. At least 3
    /// characters.
    #[serde(default, deserialize_with = "trim_optional")]
    #[validate(length(min = 3, max = 100))]
    pub last_name: Option<String>,
}

pub type ListUsersRequest = ListQuery<UserSort, ListUsersFilters>;

#[wx_api::endpoint]
#[utoipa::path(
    get,
    path = "/users",
    responses(
        (status = 200, description = "Page of users. Not a snapshot across requests.", body = CursorPage<UserRecord>)
    ),
    tag = "Users"
)]
pub async fn handler<R: UserRepository>(
    State(use_cases): State<UseCases<R>>,
    ValidatedQuery(query): ValidatedQuery<ListUsersRequest>,
) -> Result<Json<CursorPage<UserRecord>>, ApiError> {
    let ListUsersFilters {
        first_name,
        last_name,
    } = query.filters;
    let filters = UserFilters {
        first_name,
        last_name,
    };
    Ok(Json(use_cases.list_users(query.page, filters).await?))
}
