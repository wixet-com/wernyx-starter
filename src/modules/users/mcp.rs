//! The module's MCP tools: composes those in `features/` as `router.rs` composes the handlers.

use wx_api::{mcp::Tools, pagination::CursorSigner};

use super::{
    application::UseCases,
    domain::{model::AppUser, repository::UserRepository},
    features,
};

pub fn tools<R: UserRepository>(repository: R, signer: CursorSigner) -> Tools<AppUser> {
    let use_cases = UseCases::new(repository, signer);
    Tools::new().tool(features::me::tool::<R>(use_cases))
}
