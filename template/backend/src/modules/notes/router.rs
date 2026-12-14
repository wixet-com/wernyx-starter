use super::{application::UseCases, domain::repository::NoteRepository, features};
use crate::modules::users::api::AppUser;
use wernyx::{auth::AuthService, mcp::Endpoints, pagination::CursorSigner};
use wernyx_resource::crud::Crud;

/// The state of the notes operations, REST and MCP: `Crud` for the generated CRUD, the use
/// cases for the operations with other rules, and authentication (for `CurrentUser<AppUser>`).
#[derive(Clone, wernyx::FromRef)]
pub struct NotesState<R> {
    crud: Crud<R>,
    use_cases: UseCases<R>,
    auth: AuthService<AppUser>,
}

impl<R: NoteRepository> NotesState<R> {
    pub fn new(repository: R, signer: CursorSigner, auth: AuthService<AppUser>) -> Self {
        let crud = Crud::new(repository, signer);
        Self {
            use_cases: UseCases::new(crud.clone()),
            crud,
            auth,
        }
    }
}

/// Routes, with their OpenAPI, and tools of the operations declared in `features::Notes`, from
/// one state.
pub fn endpoints<R: NoteRepository>(
    repository: R,
    signer: CursorSigner,
    auth: AuthService<AppUser>,
) -> Endpoints<AppUser> {
    features::Notes::endpoints(NotesState::new(repository, signer, auth))
}
