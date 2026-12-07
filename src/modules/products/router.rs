use wx_api::utoipa_axum::router::OpenApiRouter;

use super::{application::UseCases, domain::repository::ProductRepository, features};
use crate::modules::users::api::AppUser;
use wx_api::auth::AuthService;
use wx_api::pagination::CursorSigner;
use wx_resource::crud::Crud;

/// Route state: `Crud` for the pure CRUD operations, the use cases for the other rules, and
/// authentication (for `CurrentUser<AppUser>`).
#[derive(Clone, wx_api::FromRef)]
pub struct ProductsState<R> {
    crud: Crud<R>,
    use_cases: UseCases<R>,
    auth: AuthService<AppUser>,
}

/// Routes and their OpenAPI: each handler's method and path come from its `#[utoipa::path]`.
/// `GET /users/{id}/products` belongs here, to the resource it lists, with its full path.
pub fn router<R: ProductRepository>(
    repository: R,
    signer: CursorSigner,
    auth: AuthService<AppUser>,
) -> OpenApiRouter {
    OpenApiRouter::new()
        .routes(wx_api::routes!(
            features::list_products::handler::<R>,
            features::create_product::handler::<R>,
        ))
        .routes(wx_api::routes!(
            features::get_product::handler::<R>,
            features::update_product::handler::<R>,
            features::delete_product::handler::<R>,
        ))
        .routes(wx_api::routes!(features::list_user_products::handler::<R>))
        .with_state({
            let crud = Crud::new(repository, signer);
            ProductsState {
                use_cases: UseCases::new(crud.clone()),
                crud,
                auth,
            }
        })
}
