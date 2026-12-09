//! The module's MCP tools: composes those in `features/` as `router.rs` composes the handlers.

use wx_api::{auth::AuthService, mcp::Tools, pagination::CursorSigner};
use wx_resource::{SingularState, singular::Singular};

use super::{
    application::UseCases,
    domain::{
        model::AppUser,
        repository::{ProfileRepository, UserRepository},
    },
    features,
};

pub fn tools<R: UserRepository>(repository: R, signer: CursorSigner) -> Tools<AppUser> {
    let use_cases = UseCases::new(repository, signer);
    Tools::new().tool(features::me::tool::<R>(use_cases))
}

/// `get_profile` and `update_profile`, from the same declaration as `router::profile_router`.
/// The tools take the user from the token; `auth` only completes the shared state.
pub fn profile_tools<P: ProfileRepository>(
    profiles: P,
    auth: AuthService<AppUser>,
) -> Tools<AppUser> {
    features::profile::ProfileResource::tools(&SingularState::new(Singular::new(profiles), auth))
}
