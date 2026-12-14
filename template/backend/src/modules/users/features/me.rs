use std::sync::Arc;

use super::super::{
    application::UseCases,
    domain::{model::AppUser, repository::UserRepository},
};
use wernyx::application::ApplicationError;

/// Returns the authenticated user in this application: id, email, and name.
#[wernyx_resource::operation(
    http(get = "/me", tag = "Users", response = "Authenticated local user"),
    mcp(name = "whoami", title = "Who am I")
)]
pub async fn me<R: UserRepository>(
    use_cases: UseCases<R>,
    user: Arc<AppUser>,
) -> Result<AppUser, ApplicationError> {
    Ok(use_cases.me((*user).clone()))
}
