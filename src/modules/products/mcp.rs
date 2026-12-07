//! The module's MCP tools: composes those in `features/` as `router.rs` composes the handlers.

use wx_api::{mcp::Tools, pagination::CursorSigner};
use wx_resource::crud::Crud;

use super::{domain::repository::ProductRepository, features};
use crate::modules::users::api::AppUser;

pub fn tools<R: ProductRepository>(repository: R, signer: CursorSigner) -> Tools<AppUser> {
    let crud = Crud::new(repository, signer);
    Tools::new()
        .tool(features::list_products::tool::<R>(crud.clone()))
        .tool(features::get_product::tool::<R>(crud.clone()))
        .tool(features::create_product::tool::<R>(crud.clone()))
        .tool(features::update_product::tool::<R>(crud.clone()))
        .tool(features::delete_product::tool::<R>(crud))
}
