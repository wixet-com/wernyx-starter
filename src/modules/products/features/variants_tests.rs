//! The variants' own rules: the contract of a collection nested in the user's products, the
//! validation of their input and the shape of their tools. The SQL is checked against
//! PostgreSQL in `infrastructure/postgres_repository_tests.rs`.

use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;
use wx_api::{
    auth::testing,
    axum::{
        Router,
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    },
    mcp::testing::McpTestClient,
    pagination::CursorSigner,
};
use wx_resource::{
    Owner,
    crud::{CreateIn, Delete, Get, ListIn, Resource, Update},
    testing::OwnedResource,
};

use super::super::super::{
    domain::{
        model::{NewVariant, Variant, VariantChanges},
        repository::{VariantFilters, VariantListQuery, VariantPagination, VariantPosition},
    },
    mcp, router,
};
use crate::modules::users::api::AppUser;

const ANA: Uuid = Uuid::from_u128(1);
const LUIS: Uuid = Uuid::from_u128(2);
/// The products in the fake from the start: two of Ana's and one of Luis's.
const ANA_KEYBOARD: Uuid = Uuid::from_u128(11);
const ANA_MOUSE: Uuid = Uuid::from_u128(12);
const LUIS_KEYBOARD: Uuid = Uuid::from_u128(21);

fn user(id: Uuid) -> AppUser {
    AppUser {
        id,
        email: format!("{id}@example.test"),
        first_name: String::new(),
        last_name: String::new(),
    }
}

/// Variants in memory over a fixed set of products, scoped like the SQL: by the owner, and
/// listed or created only under one of the owner's products.
#[derive(Clone, Default)]
struct FakeVariants(Arc<Mutex<Vec<Variant>>>);

fn owns(owner: Owner, product: Uuid) -> bool {
    [(ANA_KEYBOARD, ANA), (ANA_MOUSE, ANA), (LUIS_KEYBOARD, LUIS)].contains(&(product, owner.id()))
}

impl Resource for FakeVariants {
    type Item = Variant;
}

impl CreateIn for FakeVariants {
    type New = NewVariant;
    async fn create_in(
        &self,
        owner: Owner,
        product_id: Uuid,
        variant: &NewVariant,
    ) -> anyhow::Result<Option<Variant>> {
        if !owns(owner, product_id) {
            return Ok(None);
        }
        let mut rows = self.0.lock().unwrap();
        let variant = Variant {
            id: Uuid::from_u128(rows.len() as u128 + 1000),
            product_id,
            user_id: owner.id(),
            name: variant.name.clone(),
            price_cents: variant.price_cents,
        };
        rows.push(variant.clone());
        Ok(Some(variant))
    }
}

impl ListIn for FakeVariants {
    type Pagination = VariantPagination;
    type Filters = VariantFilters;
    async fn list_in(&self, query: &VariantListQuery) -> anyhow::Result<Option<Vec<Variant>>> {
        let (owner, product) = (query.filters.owner(), query.filters.parent());
        if !owns(owner, product) {
            return Ok(None);
        }
        let after = query.after.as_ref().map(|VariantPosition::Id { id }| *id);
        let mut rows: Vec<Variant> = self
            .0
            .lock()
            .unwrap()
            .iter()
            .filter(|variant| variant.product_id == product && variant.user_id == owner.id())
            .filter(|variant| after.is_none_or(|after| variant.id > after))
            .cloned()
            .collect();
        rows.sort_by_key(|variant| variant.id);
        rows.truncate(query.fetch_limit() as usize);
        Ok(Some(rows))
    }
}

impl Get for FakeVariants {
    async fn get(&self, owner: Owner, id: Uuid) -> anyhow::Result<Option<Variant>> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .iter()
            .find(|variant| variant.id == id && variant.user_id == owner.id())
            .cloned())
    }
}

impl Update for FakeVariants {
    type Changes = VariantChanges;
    async fn update(
        &self,
        owner: Owner,
        id: Uuid,
        changes: &VariantChanges,
    ) -> anyhow::Result<Option<Variant>> {
        let mut rows = self.0.lock().unwrap();
        let Some(variant) = rows
            .iter_mut()
            .find(|variant| variant.id == id && variant.user_id == owner.id())
        else {
            return Ok(None);
        };
        if let Some(name) = &changes.name {
            variant.name.clone_from(name);
        }
        if let Some(price_cents) = changes.price_cents {
            variant.price_cents = price_cents;
        }
        Ok(Some(variant.clone()))
    }
}

impl Delete for FakeVariants {
    async fn delete(&self, owner: Owner, id: Uuid) -> anyhow::Result<bool> {
        let mut rows = self.0.lock().unwrap();
        let before = rows.len();
        rows.retain(|variant| !(variant.id == id && variant.user_id == owner.id()));
        Ok(rows.len() < before)
    }
}

fn signer() -> CursorSigner {
    CursorSigner::from_key([9; 32])
}

/// Ownership and authorization of every variant operation and tool, under each user's
/// product: the other user gets `404` from Ana's product and her variants, a missing product is
/// `404`, `product_id`, `user_id` and `id` are rejected in bodies, and the cursor is bound to
/// Ana and her product.
#[tokio::test]
async fn variants_meet_the_owned_resource_contract() {
    let variants = FakeVariants::default();
    let for_tools = variants.clone();
    let checked = OwnedResource::new(
        "/products/{product_id}/variants",
        user(ANA),
        user(LUIS),
        move |auth| router::variants_router(variants.clone(), signer(), auth),
    )
    .parent(ANA_KEYBOARD, LUIS_KEYBOARD)
    .tools(move || mcp::variant_tools(for_tools.clone(), signer(), testing::anonymous()))
    .create(json!({ "name": "Spanish layout", "price_cents": 4999 }))
    .update(json!({ "price_cents": 3999 }))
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
    assert!(
        checked.contains(
            &"REST GET /products/{product_id}/variants: 404 under another user's parent or a missing one"
                .to_owned()
        ),
        "{checked:#?}"
    );
}

fn app(variants: FakeVariants, as_user: Uuid) -> Router {
    router::variants_router(variants, signer(), testing::authenticated(user(as_user)))
        .split_for_parts()
        .0
}

async fn send(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut request = Request::builder().method(method).uri(uri);
    if body.is_some() {
        request = request.header("content-type", "application/json");
    }
    let body = body.map_or_else(Body::empty, |body| Body::from(body.to_string()));
    let response = app
        .clone()
        .oneshot(request.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 65536).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn invalid_variants_are_rejected() {
    let ana = app(FakeVariants::default(), ANA);
    let collection = format!("/products/{ANA_KEYBOARD}/variants");
    for (body, field) in [
        (json!({ "name": "  ", "price_cents": 1 }), "name"),
        (json!({ "name": "A\u{7}", "price_cents": 1 }), "name"),
        (json!({ "name": "A", "price_cents": -1 }), "price_cents"),
        (
            json!({ "name": "A", "price_cents": 1_000_000_001 }),
            "price_cents",
        ),
    ] {
        let (status, error) = send(&ana, "POST", &collection, Some(body.clone())).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}: {error}");
        assert!(
            error["errors"][field].is_array(),
            "{body}: `{field}` in {error}"
        );
    }
    let (status, created) = send(
        &ana,
        "POST",
        &collection,
        Some(json!({ "name": "  Spanish layout ", "price_cents": 0 })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    assert_eq!(created["name"], "Spanish layout", "the name is trimmed");
    assert_eq!(created["product_id"], json!(ANA_KEYBOARD));

    let item = format!("/variants/{}", created["id"].as_str().unwrap());
    let (status, _) = send(&ana, "PATCH", &item, Some(json!({ "price_cents": -5 }))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, updated) = send(&ana, "PATCH", &item, Some(json!({ "name": "ISO" }))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        (updated["name"].as_str(), updated["price_cents"].as_i64()),
        (Some("ISO"), Some(0)),
        "the price left out keeps its value"
    );
    let (status, _) = send(&ana, "GET", "/products/not-a-uuid/variants", None).await;
    assert!(status.is_client_error(), "{status}");
}

#[tokio::test]
async fn each_product_lists_only_its_variants() {
    let variants = FakeVariants::default();
    let ana = app(variants.clone(), ANA);
    for product in [ANA_KEYBOARD, ANA_MOUSE] {
        let (status, _) = send(
            &ana,
            "POST",
            &format!("/products/{product}/variants"),
            Some(json!({ "name": "Black", "price_cents": 100 })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }
    let (status, page) = send(
        &ana,
        "GET",
        &format!("/products/{ANA_MOUSE}/variants"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let items = page["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["product_id"], json!(ANA_MOUSE));
    // An owned product without variants is an empty page, not `not_found`.
    let luis = app(variants, LUIS);
    let (status, page) = send(
        &luis,
        "GET",
        &format!("/products/{LUIS_KEYBOARD}/variants"),
        None,
    )
    .await;
    assert_eq!(
        (status, page["items"].as_array().map(Vec::len)),
        (StatusCode::OK, Some(0))
    );
}

#[tokio::test]
async fn variant_tools_take_the_product_next_to_their_input() {
    let client = McpTestClient::authenticated(
        user(ANA),
        mcp::variant_tools(FakeVariants::default(), signer(), testing::anonymous()),
    );
    let tools = client.list_tools().await;
    let tool = |name: &str| {
        tools
            .iter()
            .find(|tool| tool["name"] == name)
            .unwrap_or_else(|| panic!("`{name}` in {tools:#?}"))
            .clone()
    };
    let create = tool("create_variant");
    assert_eq!(
        create["inputSchema"]["required"],
        json!(["product_id", "variant"])
    );
    assert_eq!(create["annotations"]["destructiveHint"], false);
    assert_eq!(
        tool("list_variants")["inputSchema"]["required"],
        json!(["product_id", "query"])
    );
    assert_eq!(tool("list_variants")["annotations"]["readOnlyHint"], true);

    let created = client
        .call_tool(
            "create_variant",
            json!({ "product_id": ANA_KEYBOARD, "variant": { "name": "ISO", "price_cents": 10 } }),
        )
        .await;
    assert!(!created.is_error, "{}", created.content);
    let listed = client
        .call_tool(
            "list_variants",
            json!({ "product_id": ANA_KEYBOARD, "query": {} }),
        )
        .await;
    assert_eq!(listed.content["items"][0]["id"], created.content["id"]);
    let invalid = client
        .call_tool(
            "create_variant",
            json!({ "product_id": ANA_KEYBOARD, "variant": { "name": "ISO", "price_cents": -1 } }),
        )
        .await;
    assert_eq!(invalid.content["code"], "validation_error");
}
