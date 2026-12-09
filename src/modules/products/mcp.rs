//! The module's MCP tools: those of the operations declared in `features::Products`, from the
//! same state as the router.

use wx_api::{auth::AuthService, mcp::Tools, pagination::CursorSigner};

use super::{
    domain::repository::{ProductRepository, VariantRepository},
    features,
    router::ProductsState,
};
use crate::modules::users::api::AppUser;
use wx_resource::{ResourceState, crud::Crud};

pub fn tools<R: ProductRepository>(
    repository: R,
    signer: CursorSigner,
    auth: AuthService<AppUser>,
) -> Tools<AppUser> {
    features::Products::tools(&ProductsState::new(repository, signer, auth))
}

/// The tools of the products' variants, from the same state as `router::variants_router`.
pub fn variant_tools<V: VariantRepository>(
    repository: V,
    signer: CursorSigner,
    auth: AuthService<AppUser>,
) -> Tools<AppUser> {
    features::variants::Variants::tools(&ResourceState::new(Crud::new(repository, signer), auth))
}
