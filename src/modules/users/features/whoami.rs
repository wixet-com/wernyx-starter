//! MCP tool `whoami`: the local user of the token, like `GET /me`.

use std::sync::Arc;

use wx_api::{application::ApplicationError, mcp::NoInput};

use super::super::{
    application::UseCases,
    domain::{model::AppUser, repository::UserRepository},
};

/// The user comes from `wx_api::mcp` authorization, never from the arguments.
pub async fn tool<R: UserRepository>(
    use_cases: UseCases<R>,
    user: Arc<AppUser>,
    _input: NoInput,
) -> Result<AppUser, ApplicationError> {
    Ok(use_cases.me((*user).clone()))
}
