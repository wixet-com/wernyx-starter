use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering},
};

use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;
use wernyx::axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, request::Parts},
};

use super::{
    domain::{
        model::{NewNote, Note, NoteChanges},
        repository::{NoteFilters, NoteListQuery, NotePagination, NoteRepository},
    },
    router,
};
use crate::modules::users::api::AppUser;
use wernyx::{
    auth::{AuthIdentity, AuthService, AuthenticationProvider, UserResolver},
    http::ApiError,
    pagination::{CursorSigner, PageRequest, SortDirection},
};
use wernyx_resource::{
    Owner,
    crud::{Create, Crud, Delete, Get, List, Resource, Update},
    testing::OwnedResource,
};

const USER_A: Uuid = Uuid::from_u128(11);
const USER_B: Uuid = Uuid::from_u128(22);

/// Ids of created notes, never reused (they start above the users' ids).
static NEXT_ID: AtomicU64 = AtomicU64::new(100);

/// The notes.
#[derive(Clone, Default)]
struct FakeRepository(Arc<Mutex<Vec<Note>>>);

fn user(id: Uuid) -> AppUser {
    AppUser {
        id,
        email: format!("{id}@example.test"),
        first_name: String::new(),
        last_name: String::new(),
    }
}

/// The owner of the test user `id`: an `Owner` only comes from an authenticated user.
fn owner(id: Uuid) -> Owner {
    Owner::of(&user(id))
}

impl Resource for FakeRepository {
    type Item = Note;
}

impl Create for FakeRepository {
    type New = NewNote;

    async fn create(&self, owner: Owner, note: &NewNote) -> anyhow::Result<Note> {
        let item = Note {
            id: Uuid::from_u128(u128::from(NEXT_ID.fetch_add(1, Ordering::Relaxed))),
            user_id: owner.id(),
            title: note.title.clone(),
            body: note.body.clone(),
        };
        self.0.lock().unwrap().push(item.clone());
        Ok(item)
    }
}

impl List for FakeRepository {
    type Pagination = NotePagination;
    type Filters = NoteFilters;

    async fn list(&self, query: &NoteListQuery) -> anyhow::Result<Vec<Note>> {
        let mut rows: Vec<_> =
            self.0
                .lock()
                .unwrap()
                .iter()
                .filter(|item| item.user_id == query.filters.owner().id())
                .filter(|item| {
                    query.filters.filters().title.as_ref().is_none_or(|title| {
                        item.title.to_lowercase().contains(&title.to_lowercase())
                    })
                })
                .cloned()
                .collect();
        rows.sort_by(|a, b| {
            let ordering = match query.sort {
                super::domain::repository::NoteSort::Id => a.id.cmp(&b.id),
                super::domain::repository::NoteSort::Title => {
                    a.title.cmp(&b.title).then(a.id.cmp(&b.id))
                }
            };
            if query.direction == SortDirection::Desc {
                ordering.reverse()
            } else {
                ordering
            }
        });
        if let Some(after) = &query.after {
            rows.retain(|item| match (query.sort, query.direction, after) {
                (
                    super::domain::repository::NoteSort::Id,
                    SortDirection::Asc,
                    super::domain::repository::NotePosition::Id { id },
                ) => item.id > *id,
                (
                    super::domain::repository::NoteSort::Id,
                    SortDirection::Desc,
                    super::domain::repository::NotePosition::Id { id },
                ) => item.id < *id,
                (
                    super::domain::repository::NoteSort::Title,
                    SortDirection::Asc,
                    super::domain::repository::NotePosition::Title { value, id },
                ) => (item.title.as_str(), item.id) > (value.as_str(), *id),
                (
                    super::domain::repository::NoteSort::Title,
                    SortDirection::Desc,
                    super::domain::repository::NotePosition::Title { value, id },
                ) => (item.title.as_str(), item.id) < (value.as_str(), *id),
                _ => false,
            });
        }
        rows.truncate(query.fetch_limit() as usize);
        Ok(rows)
    }
}

impl Get for FakeRepository {
    async fn get(&self, owner: Owner, id: Uuid) -> anyhow::Result<Option<Note>> {
        let rows = self.0.lock().unwrap();
        Ok(rows
            .iter()
            .find(|item| item.id == id && item.user_id == owner.id())
            .cloned())
    }
}

impl Update for FakeRepository {
    type Changes = NoteChanges;

    async fn update(
        &self,
        owner: Owner,
        id: Uuid,
        changes: &NoteChanges,
    ) -> anyhow::Result<Option<Note>> {
        let mut rows = self.0.lock().unwrap();
        let Some(item) = rows
            .iter_mut()
            .find(|item| item.id == id && item.user_id == owner.id())
        else {
            return Ok(None);
        };
        if let Some(title) = &changes.title {
            item.title.clone_from(title);
        }
        if let Some(body) = &changes.body {
            item.body.clone_from(body);
        }
        Ok(Some(item.clone()))
    }
}

impl Delete for FakeRepository {
    async fn delete(&self, owner: Owner, id: Uuid) -> anyhow::Result<bool> {
        let mut rows = self.0.lock().unwrap();
        let Some(index) = rows
            .iter()
            .position(|item| item.id == id && item.user_id == owner.id())
        else {
            return Ok(false);
        };
        rows.remove(index);
        Ok(true)
    }
}

impl NoteRepository for FakeRepository {
    async fn delete_by_owner(&self, owner: Owner) -> anyhow::Result<u64> {
        let mut rows = self.0.lock().unwrap();
        let before = rows.len();
        rows.retain(|item| item.user_id != owner.id());
        Ok((before - rows.len()) as u64)
    }
}

struct TestProvider;
impl AuthenticationProvider for TestProvider {
    async fn authenticate(&self, parts: &Parts) -> Result<Option<AuthIdentity>, ApiError> {
        let Some(value) = parts.headers.get("authorization") else {
            return Ok(None);
        };
        let subject = value
            .to_str()
            .unwrap_or_default()
            .strip_prefix("Bearer ")
            .unwrap_or_default();
        AuthIdentity::new("test", subject, None)
            .map(Some)
            .map_err(|_| ApiError::Unauthorized)
    }
}

struct TestResolver;
impl UserResolver for TestResolver {
    type User = AppUser;
    async fn resolve(&self, identity: &AuthIdentity) -> anyhow::Result<Option<AppUser>> {
        let id = match identity.subject.as_str() {
            "a" => USER_A,
            "b" => USER_B,
            _ => return Ok(None),
        };
        Ok(Some(AppUser {
            id,
            email: format!("{}@example.test", identity.subject),
            first_name: String::new(),
            last_name: String::new(),
        }))
    }
}

fn app() -> (wernyx::axum::Router, FakeRepository) {
    let repository = FakeRepository::default();
    let (router, _) = router::endpoints(
        repository.clone(),
        CursorSigner::from_key([7; 32]),
        AuthService::new(TestProvider, TestResolver),
    )
    .into_router()
    .split_for_parts();
    (router, repository)
}

async fn send(
    app: wernyx::axum::Router,
    method: &str,
    uri: &str,
    subject: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(subject) = subject {
        request = request.header("authorization", format!("Bearer {subject}"));
    }
    if body.is_some() {
        request = request.header("content-type", "application/json");
    }
    let response = app
        .oneshot(
            request
                .body(Body::from(
                    body.map_or_else(String::new, |value| value.to_string()),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 65536).await.unwrap();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (status, body)
}

/// Everything an owned resource must guarantee, over every operation and tool of the module:
/// `401`/`403` without a user, the other user gets `404` and does not see the note, `id` and
/// owner fields are rejected, the cursor is bound to the owner, and write tools need
/// `mcp:write`.
#[tokio::test]
async fn notes_meet_the_owned_resource_contract() {
    let repository = FakeRepository::default();
    let signer = CursorSigner::from_key([7; 32]);
    let checked = OwnedResource::new("/notes", user(USER_A), user(USER_B), move |auth| {
        router::endpoints(repository.clone(), signer.clone(), auth)
    })
    .create(json!({ "title": "Groceries", "body": "Milk" }))
    .update(json!({ "title": "Groceries for Friday" }))
    .check()
    .await;
    // No operation or tool was left out: five routes need a user, five tools.
    let rest = checked
        .iter()
        .filter(|c| c.ends_with("403 unlinked"))
        .count();
    let tools = checked
        .iter()
        .filter(|c| c.contains(": needs mcp:write") || c.contains(": works with mcp:read"))
        .count();
    assert_eq!((rest, tools), (5, 5), "{checked:#?}");
}

#[tokio::test]
async fn create_binds_the_owner_and_normalizes_fields() {
    let (app, repository) = app();
    let (status, created) = send(
        app.clone(),
        "POST",
        "/notes",
        Some("a"),
        Some(json!({"title":"  Groceries  ","body":"  useful  "})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["user_id"], USER_A.to_string());
    assert_eq!(created["title"], "Groceries");
    assert_eq!(created["body"], "useful");
    assert_eq!(repository.0.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn create_rejects_invalid_fields() {
    let (app, repository) = app();
    for body in [
        json!({"title":"  ","body":"d"}),
        json!({"title":"n\nx","body":"d"}),
        json!({"title":"n","body":"x".repeat(2001)}),
    ] {
        assert_eq!(
            send(app.clone(), "POST", "/notes", Some("a"), Some(body))
                .await
                .0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
    assert!(repository.0.lock().unwrap().is_empty());
}

#[tokio::test]
async fn listing_filters_sorts_and_continues_by_name() {
    let (app, _) = app();
    for (subject, title) in [("a", "Alpha"), ("a", "Alpine"), ("b", "Albatross")] {
        assert_eq!(
            send(
                app.clone(),
                "POST",
                "/notes",
                Some(subject),
                Some(json!({"title":title,"body":"d"}))
            )
            .await
            .0,
            StatusCode::CREATED
        );
    }
    let (status, page) = send(
        app.clone(),
        "GET",
        "/notes?limit=1&sort=title&direction=asc&title=al",
        Some("a"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["items"].as_array().unwrap().len(), 1);
    assert_eq!(page["items"][0]["title"], "Alpha");
    assert_eq!(page["has_more"], true);
    let cursor = page["next_cursor"].as_str().unwrap();
    let (status, second) = send(
        app.clone(),
        "GET",
        &format!("/notes?limit=1&sort=title&direction=asc&title=al&after={cursor}"),
        Some("a"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(second["items"][0]["title"], "Alpine");
    assert_eq!(second["has_more"], false);
    assert_eq!(
        send(app.clone(), "GET", "/notes?limit=0", Some("a"), None)
            .await
            .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
}

#[tokio::test]
async fn update_changes_only_the_fields_sent() {
    let (app, _) = app();
    let (_, created) = send(
        app.clone(),
        "POST",
        "/notes",
        Some("a"),
        Some(json!({"title":"Groceries","body":"Milk"})),
    )
    .await;
    let uri = format!("/notes/{}", created["id"].as_str().unwrap());

    let (status, found) = send(app.clone(), "GET", &uri, Some("a"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(found, created);
    let (status, body) = send(app.clone(), "GET", "/notes/x", Some("a"), None).await;
    assert_eq!(
        (status, body["code"].clone()),
        (StatusCode::BAD_REQUEST, json!("invalid_path"))
    );

    // Only the fields sent change, normalized as in creation.
    let (status, updated) = send(
        app.clone(),
        "PATCH",
        &uri,
        Some("a"),
        Some(json!({"title":" Groceries for Friday "})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["title"], "Groceries for Friday");
    assert_eq!(updated["body"], "Milk");
    // A blank value or `null` is rejected, not taken as "no change".
    for body in [
        json!({"title":" "}),
        json!({"body":"x".repeat(2001)}),
        json!({"body":null}),
    ] {
        assert_eq!(
            send(app.clone(), "PATCH", &uri, Some("a"), Some(body))
                .await
                .0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
    let (_, found) = send(app, "GET", &uri, Some("a"), None).await;
    assert_eq!(found["user_id"], USER_A.to_string());
    assert_eq!(found["title"], "Groceries for Friday");
}

#[tokio::test]
async fn use_cases_are_transport_independent() {
    use super::domain::repository::NoteSort;
    use wernyx::application::ApplicationError;

    let crud = Crud::new(FakeRepository::default(), CursorSigner::from_key([4; 32]));
    let note = crud
        .create(
            owner(USER_A),
            NewNote {
                title: "Alpha".into(),
                body: "d".into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(note.user_id, USER_A);
    let mut input = PageRequest::first();
    input.limit = 1;
    input.sort = NoteSort::Title;
    input.direction = SortDirection::Asc;
    let filters = NoteFilters {
        title: Some("alp".to_owned()),
    };
    let page = crud
        .list(owner(USER_A), input.clone(), filters.clone())
        .await
        .unwrap();
    assert_eq!(page.items.len(), 1);
    let mut tampered = input;
    tampered.after = Some("invalid".into());
    assert!(matches!(
        crud.list(owner(USER_A), tampered, filters).await,
        Err(ApplicationError::InvalidCursor)
    ));
    assert!(matches!(
        crud.delete(owner(USER_B), note.id).await,
        Err(ApplicationError::NotFound)
    ));
    crud.delete(owner(USER_A), note.id).await.unwrap();
    assert!(matches!(
        crud.delete(owner(USER_A), note.id).await,
        Err(ApplicationError::NotFound)
    ));
}

#[test]
fn openapi_declares_bearer_auth_and_expected_contracts() {
    let openapi = router::endpoints(
        FakeRepository::default(),
        CursorSigner::from_key([7; 32]),
        wernyx::auth::testing::anonymous(),
    )
    .into_router()
    .into_openapi();
    let document = serde_json::to_value(openapi).unwrap();
    for path in ["/notes", "/notes/{id}"] {
        let operations = document["paths"][path].as_object().unwrap();
        for operation in operations.values() {
            assert_eq!(operation["security"][0]["bearerAuth"], json!([]));
            for status in ["401", "403", "500", "503"] {
                assert!(
                    operation["responses"][status].is_object(),
                    "{path} missing {status}"
                );
            }
        }
    }
    assert_eq!(
        document["components"]["schemas"]["Note"]["properties"]["id"]["format"],
        "uuid"
    );
    assert!(
        document["paths"]["/notes"]["get"]["parameters"]
            .as_array()
            .unwrap()
            .iter()
            .all(|parameter| parameter["name"] != "user_id")
    );
}

fn mcp_client(user: Uuid, repository: FakeRepository) -> wernyx::mcp::testing::McpTestClient {
    wernyx::mcp::testing::McpTestClient::authenticated(
        AppUser {
            id: user,
            email: "a@example.test".into(),
            first_name: String::new(),
            last_name: String::new(),
        },
        router::endpoints(
            repository,
            CursorSigner::from_key([7; 32]),
            wernyx::auth::testing::anonymous(),
        )
        .into_tools(),
    )
}

#[tokio::test]
async fn mcp_tools_are_annotated_by_what_they_change() {
    let tools = mcp_client(USER_A, FakeRepository::default())
        .list_tools()
        .await;
    let annotations = |name: &str| {
        tools
            .iter()
            .find(|tool| tool["name"] == name)
            .unwrap_or_else(|| panic!("missing tool {name}"))["annotations"]
            .clone()
    };
    assert_eq!(tools.len(), 5);
    assert_eq!(annotations("list_notes")["readOnlyHint"], true);
    assert_eq!(annotations("get_note")["readOnlyHint"], true);
    let update = annotations("update_note");
    assert_eq!(
        (
            update["destructiveHint"].clone(),
            update["idempotentHint"].clone()
        ),
        (json!(true), json!(true))
    );
    let create = annotations("create_note");
    assert_eq!(
        (
            create["readOnlyHint"].clone(),
            create["destructiveHint"].clone()
        ),
        (json!(false), json!(false))
    );
    let delete = annotations("delete_note");
    assert_eq!(
        (
            delete["destructiveHint"].clone(),
            delete["idempotentHint"].clone()
        ),
        (json!(true), json!(true))
    );
}

#[tokio::test]
async fn mcp_tools_reject_invalid_input() {
    let repository = FakeRepository::default();
    let client = mcp_client(USER_A, repository.clone());

    let id = Uuid::from_u128(100);
    for arguments in [
        // The changes go under `changes`, and the id is required.
        json!({ "id": id, "title": "n" }),
        json!({ "changes": { "title": "n" } }),
    ] {
        let output = client.call_tool("update_note", arguments).await;
        assert_eq!(output.content["code"], "invalid_arguments");
    }

    let output = client
        .call_tool("create_note", json!({ "title": " ", "body": "d" }))
        .await;
    assert!(output.is_error);
    assert_eq!(output.content["code"], "validation_error");
    let output = client
        .call_tool(
            "update_note",
            json!({ "id": id, "changes": { "title": " " } }),
        )
        .await;
    assert_eq!(output.content["code"], "validation_error");
    assert!(
        output.content["errors"]["changes.title"].is_array(),
        "{}",
        output.content
    );
    assert!(repository.0.lock().unwrap().is_empty());
}
