use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering},
};

use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;
use wx_api::axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, request::Parts},
};

use super::{
    domain::{
        model::{NewProduct, Product, ProductChanges},
        repository::{ProductFilters, ProductListQuery, ProductPagination, ProductRepository},
    },
    router,
};
use crate::modules::users::api::AppUser;
use wx_api::{
    auth::{AuthIdentity, AuthService, AuthenticationProvider, UserResolver},
    http::ApiError,
    pagination::{CursorSigner, PageRequest, SortDirection},
};
use wx_resource::{
    Owner,
    crud::{Create, Crud, Delete, Get, InUse, List, Resource, Update},
    testing::OwnedResource,
};

const USER_A: Uuid = Uuid::from_u128(11);
const USER_B: Uuid = Uuid::from_u128(22);

/// Ids of created products, never reused (they start above the users' ids).
static NEXT_ID: AtomicU64 = AtomicU64::new(100);

/// The products, the number of listings, and the products that have variants (which the
/// foreign key of `product_variants` keeps from being deleted).
#[derive(Clone)]
struct FakeRepository(
    Arc<Mutex<Vec<Product>>>,
    Arc<Mutex<usize>>,
    Arc<Mutex<Vec<Uuid>>>,
);

impl Default for FakeRepository {
    fn default() -> Self {
        Self(
            Arc::new(Mutex::new(Vec::new())),
            Arc::new(Mutex::new(0)),
            Arc::default(),
        )
    }
}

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
    type Item = Product;
}

impl Create for FakeRepository {
    type New = NewProduct;

    async fn create(&self, owner: Owner, product: &NewProduct) -> anyhow::Result<Product> {
        let item = Product {
            id: Uuid::from_u128(u128::from(NEXT_ID.fetch_add(1, Ordering::Relaxed))),
            user_id: owner.id(),
            name: product.name.clone(),
            description: product.description.clone(),
        };
        self.0.lock().unwrap().push(item.clone());
        Ok(item)
    }
}

impl List for FakeRepository {
    type Pagination = ProductPagination;
    type Filters = ProductFilters;

    async fn list(&self, query: &ProductListQuery) -> anyhow::Result<Vec<Product>> {
        *self.1.lock().unwrap() += 1;
        let mut rows: Vec<_> = self
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|item| item.user_id == query.filters.owner().id())
            .filter(|item| {
                query
                    .filters
                    .filters()
                    .name
                    .as_ref()
                    .is_none_or(|name| item.name.to_lowercase().contains(&name.to_lowercase()))
            })
            .cloned()
            .collect();
        rows.sort_by(|a, b| {
            let ordering = match query.sort {
                super::domain::repository::ProductSort::Id => a.id.cmp(&b.id),
                super::domain::repository::ProductSort::Name => {
                    a.name.cmp(&b.name).then(a.id.cmp(&b.id))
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
                    super::domain::repository::ProductSort::Id,
                    SortDirection::Asc,
                    super::domain::repository::ProductPosition::Id { id },
                ) => item.id > *id,
                (
                    super::domain::repository::ProductSort::Id,
                    SortDirection::Desc,
                    super::domain::repository::ProductPosition::Id { id },
                ) => item.id < *id,
                (
                    super::domain::repository::ProductSort::Name,
                    SortDirection::Asc,
                    super::domain::repository::ProductPosition::Name { value, id },
                ) => (item.name.as_str(), item.id) > (value.as_str(), *id),
                (
                    super::domain::repository::ProductSort::Name,
                    SortDirection::Desc,
                    super::domain::repository::ProductPosition::Name { value, id },
                ) => (item.name.as_str(), item.id) < (value.as_str(), *id),
                _ => false,
            });
        }
        rows.truncate(query.fetch_limit() as usize);
        Ok(rows)
    }
}

impl Get for FakeRepository {
    async fn get(&self, owner: Owner, id: Uuid) -> anyhow::Result<Option<Product>> {
        let rows = self.0.lock().unwrap();
        Ok(rows
            .iter()
            .find(|item| item.id == id && item.user_id == owner.id())
            .cloned())
    }
}

impl Update for FakeRepository {
    type Changes = ProductChanges;

    async fn update(
        &self,
        owner: Owner,
        id: Uuid,
        changes: &ProductChanges,
    ) -> anyhow::Result<Option<Product>> {
        let mut rows = self.0.lock().unwrap();
        let Some(item) = rows
            .iter_mut()
            .find(|item| item.id == id && item.user_id == owner.id())
        else {
            return Ok(None);
        };
        if let Some(name) = &changes.name {
            item.name.clone_from(name);
        }
        if let Some(description) = &changes.description {
            item.description.clone_from(description);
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
        // Like the SQL: only a row the owner deletes meets the foreign key.
        if self.2.lock().unwrap().contains(&id) {
            return Err(InUse.into());
        }
        rows.remove(index);
        Ok(true)
    }
}

impl ProductRepository for FakeRepository {
    async fn count_by_owner(&self, owner: Owner) -> anyhow::Result<i64> {
        let rows = self.0.lock().unwrap();
        Ok(rows
            .iter()
            .filter(|item| item.user_id == owner.id())
            .count() as i64)
    }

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

fn app() -> (wx_api::axum::Router, FakeRepository) {
    let repository = FakeRepository::default();
    let (router, _) = router::router(
        repository.clone(),
        CursorSigner::from_key([7; 32]),
        AuthService::new(TestProvider, TestResolver),
    )
    .split_for_parts();
    (router, repository)
}

async fn send(
    app: wx_api::axum::Router,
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
/// `401`/`403` without a user, the other user gets `404` and does not see the product, `id` and
/// owner fields are rejected, the cursor is bound to the owner, and write tools need
/// `mcp:write`.
#[tokio::test]
async fn products_meet_the_owned_resource_contract() {
    let repository = FakeRepository::default();
    let signer = CursorSigner::from_key([7; 32]);
    let (for_tools, signer_for_tools) = (repository.clone(), signer.clone());
    let checked = OwnedResource::new("/products", user(USER_A), user(USER_B), move |auth| {
        router::router(repository.clone(), signer.clone(), auth)
    })
    .tools(move || {
        super::mcp::tools(
            for_tools.clone(),
            signer_for_tools.clone(),
            wx_api::auth::testing::anonymous(),
        )
    })
    .create(json!({ "name": "Keyboard", "description": "Mechanical" }))
    .update(json!({ "name": "Keyboard TKL" }))
    .check()
    .await;
    // No operation or tool was left out: seven routes need a user, six tools.
    let rest = checked
        .iter()
        .filter(|c| c.ends_with("403 unlinked"))
        .count();
    let tools = checked
        .iter()
        .filter(|c| c.contains(": needs mcp:write") || c.contains(": works with mcp:read"))
        .count();
    assert_eq!((rest, tools), (7, 6), "{checked:#?}");
}

#[tokio::test]
async fn create_binds_the_owner_and_normalizes_fields() {
    let (app, repository) = app();
    let (status, created) = send(
        app.clone(),
        "POST",
        "/products",
        Some("a"),
        Some(json!({"name":"  Keyboard  ","description":"  useful  "})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["user_id"], USER_A.to_string());
    assert_eq!(created["name"], "Keyboard");
    assert_eq!(created["description"], "useful");
    assert_eq!(repository.0.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn create_rejects_invalid_fields() {
    let (app, repository) = app();
    for body in [
        json!({"name":"  ","description":"d"}),
        json!({"name":"n\nx","description":"d"}),
        json!({"name":"n","description":"x".repeat(2001)}),
    ] {
        assert_eq!(
            send(app.clone(), "POST", "/products", Some("a"), Some(body))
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
    for (subject, name) in [("a", "Alpha"), ("a", "Alpine"), ("b", "Albatross")] {
        assert_eq!(
            send(
                app.clone(),
                "POST",
                "/products",
                Some(subject),
                Some(json!({"name":name,"description":"d"}))
            )
            .await
            .0,
            StatusCode::CREATED
        );
    }
    let (status, page) = send(
        app.clone(),
        "GET",
        "/products?limit=1&sort=name&direction=asc&name=al",
        Some("a"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["items"].as_array().unwrap().len(), 1);
    assert_eq!(page["items"][0]["name"], "Alpha");
    assert_eq!(page["has_more"], true);
    let cursor = page["next_cursor"].as_str().unwrap();
    let (status, second) = send(
        app.clone(),
        "GET",
        &format!("/products?limit=1&sort=name&direction=asc&name=al&after={cursor}"),
        Some("a"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(second["items"][0]["name"], "Alpine");
    assert_eq!(second["has_more"], false);
    assert_eq!(
        send(app.clone(), "GET", "/products?limit=0", Some("a"), None)
            .await
            .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
}

#[tokio::test]
async fn duplicate_copies_one_of_the_users_products() {
    let (app, repository) = app();
    let (_, original) = send(
        app.clone(),
        "POST",
        "/products",
        Some("a"),
        Some(json!({"name":"Keyboard","description":"Mechanical"})),
    )
    .await;
    let uri = format!("/products/{}/duplicate", original["id"].as_str().unwrap());

    let (status, copy) = send(app.clone(), "POST", &uri, Some("a"), None).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_ne!(copy["id"], original["id"]);
    for field in ["name", "description", "user_id"] {
        assert_eq!(copy[field], original[field], "{field}");
    }
    assert_eq!(repository.0.lock().unwrap().len(), 2);

    // Another user's product, or one that does not exist, is not found and nothing is copied.
    let (status, body) = send(app.clone(), "POST", &uri, Some("b"), None).await;
    assert_eq!(
        (status, body["code"].clone()),
        (StatusCode::NOT_FOUND, json!("not_found"))
    );
    let missing = format!("/products/{}/duplicate", Uuid::from_u128(999));
    let (status, _) = send(app, "POST", &missing, Some("a"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(repository.0.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn a_product_with_variants_is_in_use() {
    let (app, repository) = app();
    let (_, created) = send(
        app.clone(),
        "POST",
        "/products",
        Some("a"),
        Some(json!({ "name": "Keyboard", "description": "Mechanical" })),
    )
    .await;
    let id: Uuid = created["id"].as_str().unwrap().parse().unwrap();
    repository.2.lock().unwrap().push(id);

    let (status, body) = send(
        app.clone(),
        "DELETE",
        &format!("/products/{id}"),
        Some("a"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["code"], "in_use");
    let output = mcp_client(USER_A, repository.clone())
        .call_tool("delete_product", json!({ "id": id }))
        .await;
    assert!(output.is_error);
    assert_eq!(output.content["code"], "in_use");
    assert_eq!(repository.0.lock().unwrap().len(), 1, "nothing was deleted");

    // Another user's product is `not_found`, not `in_use`: the conflict does not reveal it.
    let (status, _) = send(
        app.clone(),
        "DELETE",
        &format!("/products/{id}"),
        Some("b"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    repository.2.lock().unwrap().clear();
    let (status, _) = send(app, "DELETE", &format!("/products/{id}"), Some("a"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn update_changes_only_the_fields_sent() {
    let (app, _) = app();
    let (_, created) = send(
        app.clone(),
        "POST",
        "/products",
        Some("a"),
        Some(json!({"name":"Keyboard","description":"Mechanical"})),
    )
    .await;
    let uri = format!("/products/{}", created["id"].as_str().unwrap());

    let (status, found) = send(app.clone(), "GET", &uri, Some("a"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(found, created);
    let (status, body) = send(app.clone(), "GET", "/products/x", Some("a"), None).await;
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
        Some(json!({"name":" Keyboard TKL "})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["name"], "Keyboard TKL");
    assert_eq!(updated["description"], "Mechanical");
    // A blank value or `null` is rejected, not taken as "no change".
    for body in [
        json!({"name":" "}),
        json!({"description":"x".repeat(2001)}),
        json!({"description":null}),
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
    assert_eq!(found["name"], "Keyboard TKL");
}

#[tokio::test]
async fn nested_listing_reuses_products_query_and_cursor() {
    let (app, _) = app();
    for (subject, name) in [("a", "Alpha"), ("a", "Alpine"), ("b", "Albatross")] {
        send(
            app.clone(),
            "POST",
            "/products",
            Some(subject),
            Some(json!({"name": name, "description": "Description"})),
        )
        .await;
    }
    let query = "limit=1&sort=name&direction=asc&name=al";
    let (flat_status, flat) = send(
        app.clone(),
        "GET",
        &format!("/products?{query}"),
        Some("a"),
        None,
    )
    .await;
    let (nested_status, nested) = send(
        app.clone(),
        "GET",
        &format!("/users/{USER_A}/products?{query}"),
        Some("a"),
        None,
    )
    .await;
    assert_eq!(flat_status, StatusCode::OK);
    assert_eq!(nested_status, StatusCode::OK);
    assert_eq!(nested, flat);
    let cursor = nested["next_cursor"].as_str().unwrap();
    let (status, next) = send(
        app,
        "GET",
        &format!("/users/{USER_A}/products?{query}&after={cursor}"),
        Some("a"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(next["items"][0]["name"], "Alpine");
    assert_eq!(next["items"][0]["user_id"], USER_A.to_string());
}

#[tokio::test]
async fn nested_listing_requires_the_authenticated_parent_and_valid_uuid() {
    let (app, _) = app();
    assert_eq!(
        send(
            app.clone(),
            "GET",
            &format!("/users/{USER_A}/products"),
            None,
            None
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );
    for id in [USER_B, Uuid::nil()] {
        let (status, error) = send(
            app.clone(),
            "GET",
            &format!("/users/{id}/products"),
            Some("a"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(error["code"], "not_found");
    }
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/users/not-a-uuid/products")
                .header("authorization", "Bearer a")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let (status, empty) = send(
        app,
        "GET",
        &format!("/users/{USER_A}/products"),
        Some("a"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(empty["items"], json!([]));
}

#[tokio::test]
async fn use_cases_are_transport_independent_and_nested_authorization_precedes_repository_access() {
    use super::{application::UseCases, domain::repository::ProductSort};
    use wx_api::application::ApplicationError;

    let repository = FakeRepository::default();
    let signer = CursorSigner::from_key([4; 32]);
    let crud = Crud::new(repository.clone(), signer);
    let cases = UseCases::new(crud.clone());
    let product = crud
        .create(
            owner(USER_A),
            NewProduct {
                name: "Alpha".into(),
                description: "d".into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(product.user_id, USER_A);
    let mut input = PageRequest::first();
    input.limit = 1;
    input.sort = ProductSort::Name;
    input.direction = SortDirection::Asc;
    let filters = ProductFilters {
        name: Some("alp".to_owned()),
    };
    let page = crud
        .list(owner(USER_A), input.clone(), filters.clone())
        .await
        .unwrap();
    assert_eq!(page.items.len(), 1);
    let before = *repository.1.lock().unwrap();
    assert!(matches!(
        cases
            .list_user_products(owner(USER_A), USER_B, input.clone(), filters.clone())
            .await,
        Err(ApplicationError::NotFound)
    ));
    assert_eq!(*repository.1.lock().unwrap(), before);
    assert_eq!(
        cases
            .list_user_products(owner(USER_A), USER_A, input.clone(), filters.clone())
            .await
            .unwrap()
            .items
            .len(),
        1
    );
    let mut tampered = input;
    tampered.after = Some("invalid".into());
    assert!(matches!(
        crud.list(owner(USER_A), tampered, filters).await,
        Err(ApplicationError::InvalidCursor)
    ));
    assert!(matches!(
        crud.delete(owner(USER_B), product.id).await,
        Err(ApplicationError::NotFound)
    ));
    crud.delete(owner(USER_A), product.id).await.unwrap();
    assert!(matches!(
        crud.delete(owner(USER_A), product.id).await,
        Err(ApplicationError::NotFound)
    ));
}

#[test]
fn openapi_declares_bearer_auth_and_expected_contracts() {
    let openapi = router::router(
        FakeRepository::default(),
        CursorSigner::from_key([7; 32]),
        wx_api::auth::testing::anonymous(),
    )
    .into_openapi();
    let document = serde_json::to_value(openapi).unwrap();
    for path in ["/products", "/products/{id}", "/users/{id}/products"] {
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
    let nested = &document["paths"]["/users/{id}/products"]["get"];
    assert!(nested["responses"]["404"].is_object());
    assert!(
        nested["parameters"]
            .as_array()
            .unwrap()
            .iter()
            .any(|parameter| parameter["name"] == "id" && parameter["in"] == "path")
    );
    assert_eq!(
        document["components"]["schemas"]["Product"]["properties"]["id"]["format"],
        "uuid"
    );
    assert!(
        document["paths"]["/products"]["get"]["parameters"]
            .as_array()
            .unwrap()
            .iter()
            .all(|parameter| parameter["name"] != "user_id")
    );
}

fn mcp_client(user: Uuid, repository: FakeRepository) -> wx_api::mcp::testing::McpTestClient {
    wx_api::mcp::testing::McpTestClient::authenticated(
        AppUser {
            id: user,
            email: "a@example.test".into(),
            first_name: String::new(),
            last_name: String::new(),
        },
        super::mcp::tools(
            repository,
            CursorSigner::from_key([7; 32]),
            wx_api::auth::testing::anonymous(),
        ),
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
    assert_eq!(tools.len(), 6);
    assert_eq!(annotations("list_products")["readOnlyHint"], true);
    assert_eq!(annotations("get_product")["readOnlyHint"], true);
    let update = annotations("update_product");
    assert_eq!(
        (
            update["destructiveHint"].clone(),
            update["idempotentHint"].clone()
        ),
        (json!(true), json!(true))
    );
    let create = annotations("create_product");
    assert_eq!(
        (
            create["readOnlyHint"].clone(),
            create["destructiveHint"].clone()
        ),
        (json!(false), json!(false))
    );
    let duplicate = annotations("duplicate_product");
    assert_eq!(
        (
            duplicate["readOnlyHint"].clone(),
            duplicate["destructiveHint"].clone()
        ),
        (json!(false), json!(false))
    );
    let delete = annotations("delete_product");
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
        json!({ "id": id, "name": "n" }),
        json!({ "changes": { "name": "n" } }),
    ] {
        let output = client.call_tool("update_product", arguments).await;
        assert_eq!(output.content["code"], "invalid_arguments");
    }

    let output = client
        .call_tool("create_product", json!({ "name": " ", "description": "d" }))
        .await;
    assert!(output.is_error);
    assert_eq!(output.content["code"], "validation_error");
    let output = client
        .call_tool(
            "update_product",
            json!({ "id": id, "changes": { "name": " " } }),
        )
        .await;
    assert_eq!(output.content["code"], "validation_error");
    assert!(
        output.content["errors"]["changes.name"].is_array(),
        "{}",
        output.content
    );
    assert!(repository.0.lock().unwrap().is_empty());
}
