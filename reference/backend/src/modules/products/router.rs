use super::{
    application::UseCases,
    domain::repository::{ProductRepository, VariantRepository},
    features,
};
use crate::modules::users::api::AppUser;
use wernyx::{auth::AuthService, mcp::Endpoints, pagination::CursorSigner};
use wernyx_resource::{ResourceState, crud::Crud};

/// The state of the products operations, REST and MCP: `Crud` for the generated CRUD, the use
/// cases for the operations with other rules, and authentication (for `CurrentUser<AppUser>`).
#[derive(Clone, wernyx::FromRef)]
pub struct ProductsState<R> {
    crud: Crud<R>,
    use_cases: UseCases<R>,
    auth: AuthService<AppUser>,
}

impl<R: ProductRepository> ProductsState<R> {
    pub fn new(repository: R, signer: CursorSigner, auth: AuthService<AppUser>) -> Self {
        let crud = Crud::new(repository, signer);
        Self {
            use_cases: UseCases::new(crud.clone()),
            crud,
            auth,
        }
    }
}

/// Routes, with their OpenAPI, and tools of the operations declared in `features::Products`,
/// from one state.
pub fn endpoints<R: ProductRepository>(
    repository: R,
    signer: CursorSigner,
    auth: AuthService<AppUser>,
) -> Endpoints<AppUser> {
    features::Products::endpoints(ProductsState::new(repository, signer, auth))
}

/// Routes and tools of the products' variants (`features::variants::Variants`).
pub fn variant_endpoints<V: VariantRepository>(
    repository: V,
    signer: CursorSigner,
    auth: AuthService<AppUser>,
) -> Endpoints<AppUser> {
    features::variants::Variants::endpoints(ResourceState::new(Crud::new(repository, signer), auth))
}
