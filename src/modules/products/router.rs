use wx_api::utoipa_axum::router::OpenApiRouter;

use super::{
    application::UseCases,
    domain::repository::{ProductRepository, VariantRepository},
    features,
};
use crate::modules::users::api::AppUser;
use wx_api::auth::AuthService;
use wx_api::pagination::CursorSigner;
use wx_resource::{ResourceState, crud::Crud};

/// The state of the products operations, REST and MCP: `Crud` for the generated CRUD, the use
/// cases for the operations with other rules, and authentication (for `CurrentUser<AppUser>`).
#[derive(Clone, wx_api::FromRef)]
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

/// Routes and their OpenAPI: those of the operations declared in `features::Products`.
pub fn router<R: ProductRepository>(
    repository: R,
    signer: CursorSigner,
    auth: AuthService<AppUser>,
) -> OpenApiRouter {
    features::Products::router(ProductsState::new(repository, signer, auth))
}

/// Routes of the products' variants (`features::variants::Variants`) and their OpenAPI.
pub fn variants_router<V: VariantRepository>(
    repository: V,
    signer: CursorSigner,
    auth: AuthService<AppUser>,
) -> OpenApiRouter {
    features::variants::Variants::router(ResourceState::new(Crud::new(repository, signer), auth))
}
