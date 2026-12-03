//! The module's MCP tools: composes those in `features/` as `router.rs` composes the handlers.

use wx_api::{
    mcp::{Tool, Tools},
    pagination::CursorSigner,
};

use super::{
    application::UseCases,
    domain::{model::AppUser, repository::UserRepository},
    features,
};

pub fn tools<R: UserRepository>(repository: R, signer: CursorSigner) -> Tools<AppUser> {
    let use_cases = UseCases::new(repository, signer);
    Tools::new().tool(
        Tool::read_only(
            "whoami",
            "Returns the authenticated user in this application: id, email, and name.",
            use_cases,
            features::whoami::tool::<R>,
        )
        .title("Who am I"),
    )
}
