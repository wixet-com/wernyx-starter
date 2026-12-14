//! Real isolation test through HTTP, CurrentUser, repositories, and PostgreSQL, with the
//! three modules composed as in bootstrap.
//! TEST_DATABASE_URL=postgres://... cargo test postgres_products -- --ignored
//!
//! It also runs `wernyx_resource::testing::OwnedResource` over the PostgreSQL repositories.

use anyhow::{Context, ensure};
use deadpool_postgres::{Manager, Pool};
use serde_json::{Value, json};
use tokio_postgres::NoTls;
use tower::ServiceExt;
use uuid::Uuid;
use wernyx::axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};

use super::{
    account,
    products::{
        self,
        infrastructure::{PostgresProductRepository, PostgresVariantRepository},
    },
    users::{self, api::AppUser},
};
use wernyx::{
    auth::{AuthIdentity, AuthService, AuthenticationProvider},
    http::ApiError,
    pagination::CursorSigner,
};
use wernyx_resource::testing::OwnedResource;

const ALICE: Uuid = Uuid::from_u128(1);
const BOB: Uuid = Uuid::from_u128(2);

struct Identity(Option<AuthIdentity>);
impl AuthenticationProvider for Identity {
    async fn authenticate(
        &self,
        _: &wernyx::axum::http::request::Parts,
    ) -> Result<Option<AuthIdentity>, ApiError> {
        Ok(self.0.clone())
    }
}

fn app(pool: &Pool, subject: Option<&str>) -> Router {
    let metrics = users::infrastructure::UserMetrics::new(&wernyx::metrics::meter("users"));
    let user_repository = users::infrastructure::PostgresUserRepository::new(pool.clone(), metrics);
    let signer = CursorSigner::from_key([21; 32]);
    let auth =
        AuthService::new(
            Identity(subject.map(|subject| {
                AuthIdentity::new("https://auth.example.test", subject, None).unwrap()
            })),
            user_repository.clone(),
        );
    let product_repository = products::infrastructure::PostgresProductRepository::new(pool.clone());
    let variant_repository = products::infrastructure::PostgresVariantRepository::new(pool.clone());
    let account = account::router::endpoints(
        users::api::service(user_repository.clone(), signer.clone()),
        products::api::service(product_repository.clone(), signer.clone()),
        auth.clone(),
    );
    let (router, openapi) = users::router::endpoints(user_repository, signer.clone(), auth.clone())
        .merge(products::router::variant_endpoints(
            variant_repository,
            signer.clone(),
            auth.clone(),
        ))
        .merge(products::router::endpoints(
            product_repository,
            signer,
            auth,
        ))
        .merge(account)
        .into_router()
        .split_for_parts();
    // The merged document keeps the modules; `/me` combines GET (users) and DELETE (account).
    assert!(openapi.paths.paths.contains_key("/users"));
    assert!(openapi.paths.paths.contains_key("/products"));
    let me = &openapi.paths.paths["/me"];
    assert!(me.get.is_some() && me.delete.is_some());
    router
}

async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> anyhow::Result<(StatusCode, Value)> {
    let mut request = Request::builder().method(method).uri(uri);
    let body = match body {
        Some(value) => {
            request = request.header("content-type", "application/json");
            Body::from(value.to_string())
        }
        None => Body::empty(),
    };
    let response = app.clone().oneshot(request.body(body)?).await?;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await?;
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, body))
}

async fn create(app: &Router, owner: Uuid, name: &str, description: &str) -> anyhow::Result<Uuid> {
    let (status, body) = send(
        app,
        Method::POST,
        "/products",
        Some(json!({"name": name, "description": description})),
    )
    .await?;
    ensure!(
        status == StatusCode::CREATED,
        "Product not created: {status} {body}"
    );
    let id = Uuid::parse_str(body["id"].as_str().context("Missing ID")?)?;
    ensure!(id.get_version_num() == 7, "ID not generated as UUIDv7");
    ensure!(body["user_id"] == owner.to_string(), "Wrong owner");
    ensure!(
        body["name"] == name.trim() && body["description"] == description.trim(),
        "Data is not normalized"
    );
    Ok(id)
}

async fn collect(app: &Router, owner: Uuid, query: &str) -> anyhow::Result<Vec<Uuid>> {
    let mut cursor = None;
    let mut ids = Vec::new();
    for _ in 0..30 {
        let suffix = cursor
            .as_ref()
            .map(|value| format!("&after={value}"))
            .unwrap_or_default();
        let (status, body) = send(
            app,
            Method::GET,
            &format!("/products?limit=2&{query}{suffix}"),
            None,
        )
        .await?;
        ensure!(status == StatusCode::OK, "Listing fails: {status}: {body}");
        let items = body["items"].as_array().context("Missing items")?;
        ensure!(items.len() <= 2, "Limit not respected");
        for row in items {
            ensure!(
                row["user_id"] == owner.to_string(),
                "Products of another user leaked"
            );
            let id = Uuid::parse_str(row["id"].as_str().context("Missing ID")?)?;
            ensure!(!ids.contains(&id), "Row repeated across pages");
            ids.push(id);
        }
        if body["has_more"] == false {
            ensure!(
                body["next_cursor"].is_null(),
                "Cursor at the end of the listing"
            );
            return Ok(ids);
        }
        ensure!(items.len() == 2, "Incomplete intermediate page");
        cursor = Some(
            body["next_cursor"]
                .as_str()
                .context("Missing cursor")?
                .to_owned(),
        );
    }
    anyhow::bail!("Pagination does not end")
}

async fn exercise(pool: &Pool) -> anyhow::Result<()> {
    let client = pool.get().await?;
    for (id, subject) in [(ALICE, "alice"), (BOB, "bob")] {
        client.execute("INSERT INTO users (id, first_name, last_name, email, auth_issuer, auth_subject) VALUES ($1, $2::text, '', $3, $4, $2::text)", &[&id, &subject, &format!("{subject}@example.test"), &"https://auth.example.test"]).await?;
    }
    let alice = app(pool, Some("alice"));
    let bob = app(pool, Some("bob"));
    let anonymous = app(pool, None);
    for (method, uri, body) in [
        (Method::GET, "/products".to_owned(), None),
        (
            Method::POST,
            "/products".to_owned(),
            Some(json!({"name":"Product", "description":"Description"})),
        ),
        (Method::GET, format!("/products/{}", Uuid::nil()), None),
        (
            Method::PATCH,
            format!("/products/{}", Uuid::nil()),
            Some(json!({"name":"Product"})),
        ),
        (Method::DELETE, format!("/products/{}", Uuid::nil()), None),
    ] {
        ensure!(
            send(&anonymous, method, &uri, body).await?.0 == StatusCode::UNAUTHORIZED,
            "An endpoint allows access without a user"
        );
    }
    ensure!(
        collect(&alice, ALICE, "sort=id&direction=desc")
            .await?
            .is_empty(),
        "Initial listing not empty"
    );
    let own = create(&alice, ALICE, " SharedName ", " Description ").await?;
    let foreign = create(&bob, BOB, "SharedName", "PRIVATE_B").await?;
    for name in ["Alpha", "Alpha", "Beta", "50%_real", "50XXfake"] {
        create(&alice, ALICE, name, "Description").await?;
    }
    create(&alice, ALICE, &"á".repeat(100), &"ñ".repeat(2000)).await?;

    // The four SQL variants keep the scope and break ties between repeated names.
    for sort in ["id", "name"] {
        for direction in ["asc", "desc"] {
            let tie = if sort == "id" {
                String::new()
            } else {
                format!(", id {direction}")
            };
            let expected: Vec<Uuid> = client.query(&format!("SELECT id FROM products WHERE user_id = $1 ORDER BY {sort} {direction}{tie}"), &[&ALICE]).await?.iter().map(|row| row.get(0)).collect();
            ensure!(
                collect(&alice, ALICE, &format!("sort={sort}&direction={direction}")).await?
                    == expected,
                "Wrong order: {sort} {direction}"
            );
        }
    }
    ensure!(
        collect(&bob, BOB, "sort=name&direction=asc").await? == vec![foreign],
        "The second owner is not isolated"
    );
    let (status, flat) = send(
        &alice,
        Method::GET,
        "/products?limit=2&sort=name&direction=asc",
        None,
    )
    .await?;
    ensure!(status == StatusCode::OK, "Flat route fails");
    let nested_path = format!("/users/{ALICE}/products?limit=2&sort=name&direction=asc");
    let (status, nested) = send(&alice, Method::GET, &nested_path, None).await?;
    ensure!(
        status == StatusCode::OK && nested == flat,
        "The nested route does not share listing and cursor"
    );
    let token = nested["next_cursor"]
        .as_str()
        .context("Missing nested cursor")?;
    ensure!(
        send(
            &alice,
            Method::GET,
            &format!("{nested_path}&after={token}"),
            None
        )
        .await?
        .0 == StatusCode::OK,
        "The nested page does not continue"
    );
    ensure!(
        send(&alice, Method::GET, &format!("/users/{BOB}/products"), None)
            .await?
            .0
            == StatusCode::NOT_FOUND,
        "The parent allows querying another user's products"
    );
    ensure!(
        send(&anonymous, Method::GET, &nested_path, None).await?.0 == StatusCode::UNAUTHORIZED,
        "Public nested route"
    );
    let (status, user) = send(&alice, Method::GET, &format!("/users/{ALICE}"), None).await?;
    ensure!(
        status == StatusCode::OK && user["id"] == ALICE.to_string(),
        "Nesting breaks the get-user endpoint"
    );
    ensure!(
        collect(&alice, ALICE, "sort=name&direction=desc&name=ALPHA")
            .await?
            .len()
            == 2,
        "The filter is not case-insensitive"
    );
    ensure!(
        collect(&alice, ALICE, "name=%25_").await?.len() == 1,
        "Filters interpret wildcards"
    );

    for body in [
        json!({"name":"", "description":"Description"}),
        json!({"name":"Name", "description":" "}),
        json!({"name":"x".repeat(101), "description":"Description"}),
        json!({"name":"Name", "description":"x".repeat(2001)}),
        json!({"name":"Name", "description":"Description", "user_id": BOB}),
        json!({"name":"Name", "description":"Description", "owner_id": BOB}),
        json!({"name":"Two\nlines", "description":"Description"}),
        json!({"name":"Name", "description":"Tab\tseparated"}),
        json!({"name":"Name", "description":"Bell\u{7}"}),
    ] {
        ensure!(
            send(&alice, Method::POST, "/products", Some(body)).await?.0
                == StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid input accepted"
        );
    }
    for query in [
        format!("user_id={BOB}"),
        "sort=user_id".to_owned(),
        "sort=id%3BDROP%20TABLE%20products".to_owned(),
    ] {
        ensure!(
            send(&alice, Method::GET, &format!("/products?{query}"), None)
                .await?
                .0
                == StatusCode::BAD_REQUEST,
            "Disallowed query field"
        );
    }
    ensure!(
        send(&alice, Method::GET, "/products?name=%00", None)
            .await?
            .0
            == StatusCode::UNPROCESSABLE_ENTITY,
        "A filter with NUL reaches PostgreSQL"
    );

    let (_, first) = send(&alice, Method::GET, "/products?limit=1", None).await?;
    let cursor = first["next_cursor"].as_str().context("Missing cursor")?;
    let (status, body) = send(
        &bob,
        Method::GET,
        &format!("/products?limit=1&after={cursor}"),
        None,
    )
    .await?;
    ensure!(
        status == StatusCode::BAD_REQUEST && body["code"] == "invalid_cursor",
        "A cursor can be reused across users"
    );
    let (_, users_page) = send(&alice, Method::GET, "/users?limit=1", None).await?;
    let users_cursor = users_page["next_cursor"]
        .as_str()
        .context("Missing users cursor")?;
    ensure!(
        send(
            &alice,
            Method::GET,
            &format!("/products?after={users_cursor}"),
            None
        )
        .await?
        .0 == StatusCode::BAD_REQUEST,
        "Cursor of another entity accepted"
    );

    // Reading and changing one product: the owner is part of the SQL condition.
    let (status, body) = send(&alice, Method::GET, &format!("/products/{own}"), None).await?;
    ensure!(
        status == StatusCode::OK && body["name"] == "SharedName" && body["user_id"] == json!(ALICE),
        "Reading an owned product failed: {status} {body}"
    );
    ensure!(
        send(&alice, Method::GET, &format!("/products/{foreign}"), None)
            .await?
            .0
            == StatusCode::NOT_FOUND,
        "Reading another user's product is allowed"
    );
    let (status, body) = send(
        &alice,
        Method::PATCH,
        &format!("/products/{own}"),
        Some(json!({"description": " Changed "})),
    )
    .await?;
    ensure!(
        status == StatusCode::OK
            && body["name"] == "SharedName"
            && body["description"] == "Changed",
        "A partial update must change only the fields sent: {status} {body}"
    );
    let (status, body) = send(
        &alice,
        Method::PATCH,
        &format!("/products/{own}"),
        Some(json!({"description": " First line\r\n\r\nThird line\r"})),
    )
    .await?;
    ensure!(
        status == StatusCode::OK && body["description"] == "First line\n\nThird line",
        "A multi-line description must keep its line breaks as line feeds: {status} {body}"
    );
    let (_, body) = send(&alice, Method::GET, &format!("/products/{own}"), None).await?;
    ensure!(
        body["description"] == "First line\n\nThird line",
        "A multi-line description must be stored as sent: {body}"
    );
    ensure!(
        send(
            &alice,
            Method::PATCH,
            &format!("/products/{own}"),
            Some(json!({"description": "Bell\u{7}"}))
        )
        .await?
        .0 == StatusCode::UNPROCESSABLE_ENTITY,
        "A control character other than a line break must be rejected"
    );
    ensure!(
        send(
            &alice,
            Method::PATCH,
            &format!("/products/{foreign}"),
            Some(json!({"name": "Taken"})),
        )
        .await?
        .0 == StatusCode::NOT_FOUND,
        "Changing another user's product is allowed"
    );
    let foreign_unchanged: bool = client
        .query_one(
            "SELECT name = 'SharedName' AND description = 'PRIVATE_B' FROM products WHERE id = $1",
            &[&foreign],
        )
        .await?
        .get(0);
    ensure!(
        foreign_unchanged,
        "Another user's attempt changed the product"
    );

    ensure!(
        send(
            &alice,
            Method::DELETE,
            &format!("/products/{foreign}"),
            None
        )
        .await?
        .0 == StatusCode::NOT_FOUND,
        "Deleting another user's products is allowed"
    );
    ensure!(
        send(
            &alice,
            Method::DELETE,
            &format!("/products/{}", Uuid::nil()),
            None
        )
        .await?
        .0 == StatusCode::NOT_FOUND,
        "Errors reveal existence"
    );
    ensure!(
        send(&alice, Method::DELETE, &format!("/products/{own}"), None)
            .await?
            .0
            == StatusCode::NO_CONTENT,
        "Deleting an owned product is not allowed"
    );
    ensure!(
        send(&alice, Method::DELETE, &format!("/products/{own}"), None)
            .await?
            .0
            == StatusCode::NOT_FOUND,
        "Wrong repeated deletion"
    );
    let foreign_still_exists: bool = client
        .query_one(
            "SELECT EXISTS (SELECT 1 FROM products WHERE id = $1 AND user_id = $2)",
            &[&foreign, &BOB],
        )
        .await?
        .get(0);
    ensure!(
        foreign_still_exists,
        "Another user's attempt deleted the product"
    );
    // The public CRUD translates another module's RESTRICT FK to 409, without cascading.
    let (status, body) = send(&alice, Method::DELETE, &format!("/users/{ALICE}"), None).await?;
    ensure!(
        status == StatusCode::CONFLICT && body["code"] == "user_in_use",
        "Deleting a user with products must return 409 user_in_use: {status} {body}"
    );
    ensure!(
        user_exists(pool, ALICE).await? && products_of(pool, ALICE).await? > 0,
        "There must be no cascading deletion through the users CRUD"
    );
    drop(client);
    variants(pool).await?;
    account_deletion(pool).await
}

async fn variants_of(pool: &Pool, owner: Uuid) -> anyhow::Result<i64> {
    Ok(pool
        .get()
        .await?
        .query_one(
            "SELECT count(*) FROM product_variants WHERE user_id = $1",
            &[&owner],
        )
        .await?
        .get(0))
}

async fn product_of(pool: &Pool, owner: Uuid, skip: i64) -> anyhow::Result<Uuid> {
    Ok(pool
        .get()
        .await?
        .query_one(
            "SELECT id FROM products WHERE user_id = $1 ORDER BY id OFFSET $2 LIMIT 1",
            &[&owner, &skip],
        )
        .await?
        .get(0))
}

/// A product's variants over the real SQL: created and listed only under one of the owner's
/// products, scoped by their own owner, a cursor bound to its product, the composite foreign
/// key and the price check, and a product with variants that cannot be deleted. Leaves two
/// variants of Alice's and one of Bob's for the account deletion.
async fn variants(pool: &Pool) -> anyhow::Result<()> {
    let alice = app(pool, Some("alice"));
    let bob = app(pool, Some("bob"));
    let (keyboard, mouse) = (
        product_of(pool, ALICE, 0).await?,
        product_of(pool, ALICE, 1).await?,
    );
    let bobs = product_of(pool, BOB, 0).await?;
    let under = |product: Uuid| format!("/products/{product}/variants");

    let (status, created) = send(
        &alice,
        Method::POST,
        &under(keyboard),
        Some(json!({ "name": " Black ", "price_cents": 100 })),
    )
    .await?;
    ensure!(
        status == StatusCode::CREATED,
        "Variant not created: {status} {created}"
    );
    let first = Uuid::parse_str(created["id"].as_str().context("Missing ID")?)?;
    ensure!(first.get_version_num() == 7, "ID not generated as UUIDv7");
    ensure!(
        created["product_id"] == keyboard.to_string()
            && created["user_id"] == ALICE.to_string()
            && created["name"] == "Black",
        "Wrong variant: {created}"
    );
    for product in [bobs, Uuid::max()] {
        let (status, _) = send(
            &alice,
            Method::POST,
            &under(product),
            Some(json!({ "name": "Stolen", "price_cents": 1 })),
        )
        .await?;
        ensure!(
            status == StatusCode::NOT_FOUND,
            "Creating under another user's or a missing product: {status}"
        );
        let (status, _) = send(&alice, Method::GET, &under(product), None).await?;
        ensure!(
            status == StatusCode::NOT_FOUND,
            "Listing under another user's or a missing product: {status}"
        );
    }
    ensure!(variants_of(pool, BOB).await? == 0, "A variant went to Bob");
    let (status, page) = send(&bob, Method::GET, &under(bobs), None).await?;
    ensure!(
        status == StatusCode::OK && page["items"] == json!([]),
        "An owned product without variants is an empty page: {status} {page}"
    );

    // Three variants of the keyboard, two of them per page; the cursor is the keyboard's.
    for name in ["White", "Red"] {
        let (status, _) = send(
            &alice,
            Method::POST,
            &under(keyboard),
            Some(json!({ "name": name, "price_cents": 200 })),
        )
        .await?;
        ensure!(
            status == StatusCode::CREATED,
            "Variant not created: {status}"
        );
    }
    let (status, page) = send(
        &alice,
        Method::GET,
        &format!("{}?limit=2", under(keyboard)),
        None,
    )
    .await?;
    ensure!(
        status == StatusCode::OK && page["items"].as_array().map(Vec::len) == Some(2),
        "First page: {status} {page}"
    );
    let cursor = page["next_cursor"].as_str().context("Missing cursor")?;
    let (status, next) = send(
        &alice,
        Method::GET,
        &format!("{}?limit=2&after={cursor}", under(keyboard)),
        None,
    )
    .await?;
    ensure!(
        status == StatusCode::OK
            && next["items"].as_array().map(Vec::len) == Some(1)
            && next["has_more"] == false,
        "Second page: {status} {next}"
    );
    let (status, _) = send(
        &alice,
        Method::GET,
        &format!("{}?limit=2&after={cursor}", under(mouse)),
        None,
    )
    .await?;
    ensure!(
        status == StatusCode::BAD_REQUEST,
        "A cursor of one product must be rejected under another: {status}"
    );

    let item = format!("/variants/{first}");
    for method in [Method::GET, Method::DELETE] {
        let (status, _) = send(&bob, method.clone(), &item, None).await?;
        ensure!(
            status == StatusCode::NOT_FOUND,
            "{method} of another user's variant: {status}"
        );
    }
    let (status, _) = send(
        &bob,
        Method::PATCH,
        &item,
        Some(json!({ "price_cents": 1 })),
    )
    .await?;
    ensure!(
        status == StatusCode::NOT_FOUND,
        "PATCH of another user's variant: {status}"
    );
    let (status, updated) = send(
        &alice,
        Method::PATCH,
        &item,
        Some(json!({ "price_cents": 50 })),
    )
    .await?;
    ensure!(
        status == StatusCode::OK && updated["price_cents"] == 50 && updated["name"] == "Black",
        "PATCH keeps what is left out: {status} {updated}"
    );

    // A product with variants is in use; another user's is not found, not in use.
    let (status, body) = send(
        &alice,
        Method::DELETE,
        &format!("/products/{keyboard}"),
        None,
    )
    .await?;
    ensure!(
        status == StatusCode::CONFLICT && body["code"] == "in_use",
        "Deleting a product with variants: {status} {body}"
    );
    let (status, _) = send(&bob, Method::DELETE, &format!("/products/{keyboard}"), None).await?;
    ensure!(
        status == StatusCode::NOT_FOUND,
        "Bob deleting Alice's product: {status}"
    );

    // The database keeps the variant's owner equal to its product's, and the price valid.
    let client = pool.get().await?;
    let foreign = client
        .execute(
            "INSERT INTO product_variants (product_id, user_id, name, price_cents) VALUES ($1, $2, 'X', 1)",
            &[&keyboard, &BOB],
        )
        .await;
    ensure!(
        foreign.is_err_and(|error| wernyx::database::is_referenced(&error)),
        "A variant whose owner is not its product's must be rejected"
    );
    let negative = client
        .execute(
            "INSERT INTO product_variants (product_id, user_id, name, price_cents) VALUES ($1, $2, 'X', -1)",
            &[&keyboard, &ALICE],
        )
        .await;
    ensure!(negative.is_err(), "A negative price must be rejected");
    drop(client);

    let (status, _) = send(&alice, Method::DELETE, &item, None).await?;
    ensure!(
        status == StatusCode::NO_CONTENT,
        "Deleting a variant: {status}"
    );
    let (status, _) = send(&alice, Method::DELETE, &item, None).await?;
    ensure!(status == StatusCode::NOT_FOUND, "A second delete: {status}");
    let (status, _) = send(
        &bob,
        Method::POST,
        &under(bobs),
        Some(json!({ "name": "Bob's", "price_cents": 1 })),
    )
    .await?;
    ensure!(status == StatusCode::CREATED, "Bob's variant: {status}");
    ensure!(
        variants_of(pool, ALICE).await? == 2 && variants_of(pool, BOB).await? == 1,
        "Two variants of Alice's and one of Bob's remain"
    );
    Ok(())
}

async fn products_of(pool: &Pool, owner: Uuid) -> anyhow::Result<i64> {
    Ok(pool
        .get()
        .await?
        .query_one(
            "SELECT count(*) FROM products WHERE user_id = $1",
            &[&owner],
        )
        .await?
        .get(0))
}

async fn user_exists(pool: &Pool, id: Uuid) -> anyhow::Result<bool> {
    Ok(pool
        .get()
        .await?
        .query_one("SELECT EXISTS (SELECT 1 FROM users WHERE id = $1)", &[&id])
        .await?
        .get(0))
}

/// `GET /me/summary` and `DELETE /me` (`account` module) over the three real modules. The
/// deletion is two steps, each atomic within its module: tests the intermediate state, the
/// conflict caused by a product created between them, and that repeating it completes it.
async fn account_deletion(pool: &Pool) -> anyhow::Result<()> {
    let alice = app(pool, Some("alice"));
    let alice_products = products_of(pool, ALICE).await?;
    let bob_products = products_of(pool, BOB).await?;
    let bob_variants = variants_of(pool, BOB).await?;
    ensure!(
        variants_of(pool, ALICE).await? > 0,
        "The scenario needs variants of the deleted account"
    );
    ensure!(
        alice_products > 0 && bob_products > 0,
        "The scenario needs products of both users"
    );
    let (status, me) = send(&alice, Method::GET, "/me", None).await?;
    ensure!(
        status == StatusCode::OK && me["id"] == ALICE.to_string(),
        "GET /me (users) does not coexist with DELETE /me (account): {status}"
    );
    let (status, summary) = send(&alice, Method::GET, "/me/summary", None).await?;
    ensure!(
        status == StatusCode::OK
            && summary["user"]["id"] == ALICE.to_string()
            && summary["product_count"] == alice_products,
        "The summary must count only the authenticated user's products: {summary}"
    );
    ensure!(
        send(&app(pool, None), Method::DELETE, "/me", None).await?.0 == StatusCode::UNAUTHORIZED,
        "Deletion does not require authentication"
    );

    // Another request creates a product between the two steps: the FK prevents deleting the user.
    pool.get()
        .await?
        .batch_execute(&format!(
            "CREATE FUNCTION recreate_alice_product() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN
                 INSERT INTO products (user_id, name, description) VALUES ('{ALICE}', 'New', '');
                 RETURN NULL;
             END $$;
             CREATE TRIGGER recreate_alice_product AFTER DELETE ON products
             FOR EACH STATEMENT EXECUTE FUNCTION recreate_alice_product();"
        ))
        .await?;
    let (status, body) = send(&alice, Method::DELETE, "/me", None).await?;
    ensure!(
        status == StatusCode::CONFLICT && body["code"] == "user_in_use",
        "A product created during the deletion must return 409 user_in_use: {status} {body}"
    );
    ensure!(
        user_exists(pool, ALICE).await? && products_of(pool, ALICE).await? == 1,
        "The user must still exist with the new product"
    );
    pool.get()
        .await?
        .batch_execute(
            "DROP TRIGGER recreate_alice_product ON products; DROP FUNCTION recreate_alice_product();",
        )
        .await?;

    // The second step fails: accepted intermediate state, with the user and no products.
    pool.get()
        .await?
        .batch_execute(&format!(
            "CREATE FUNCTION block_alice_deletion() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN RAISE EXCEPTION 'simulated failure'; END $$;
             CREATE TRIGGER block_alice_deletion BEFORE DELETE ON users
             FOR EACH ROW WHEN (OLD.id = '{ALICE}') EXECUTE FUNCTION block_alice_deletion();"
        ))
        .await?;
    let (status, _) = send(&alice, Method::DELETE, "/me", None).await?;
    ensure!(
        status == StatusCode::INTERNAL_SERVER_ERROR,
        "Failure not propagated: {status}"
    );
    ensure!(
        products_of(pool, ALICE).await? == 0 && user_exists(pool, ALICE).await?,
        "After the second step fails, the user must remain with no products"
    );
    pool.get()
        .await?
        .batch_execute(
            "DROP TRIGGER block_alice_deletion ON users; DROP FUNCTION block_alice_deletion();",
        )
        .await?;

    // Repeating the deletion completes it.
    let (status, body) = send(&alice, Method::DELETE, "/me", None).await?;
    ensure!(
        status == StatusCode::NO_CONTENT,
        "Deletion failed: {status} {body}"
    );
    ensure!(!user_exists(pool, ALICE).await?, "The account still exists");
    ensure!(
        products_of(pool, ALICE).await? == 0 && variants_of(pool, ALICE).await? == 0,
        "Products or variants of the account remain"
    );
    ensure!(
        products_of(pool, BOB).await? == bob_products
            && variants_of(pool, BOB).await? == bob_variants
            && user_exists(pool, BOB).await?,
        "The deletion affected another account"
    );
    // Without a profile in the identity there is no reprovisioning: no local user remains.
    ensure!(
        send(&alice, Method::DELETE, "/me", None).await?.0 == StatusCode::FORBIDDEN,
        "An identity without a local account must not be able to repeat the deletion"
    );
    Ok(())
}

/// Runs `test` over a pool whose `search_path` is a new schema built from
/// `sql/schema/schema.sql`, and drops the schema afterwards, whatever the result.
async fn with_database(
    prefix: &str,
    test: impl AsyncFnOnce(&Pool) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let url = std::env::var("TEST_DATABASE_URL").context("Set TEST_DATABASE_URL")?;
    let (admin, connection) = tokio_postgres::connect(&url, NoTls).await?;
    let task = tokio::spawn(connection);
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let schema = format!("{prefix}_{unique}");
    super::test_database_tests::create_schema(&admin, &schema).await?;
    let mut config: tokio_postgres::Config = url.parse()?;
    config.options(format!("-c search_path={schema}"));
    let pool = Pool::builder(Manager::new(config, NoTls))
        .max_size(4)
        .build()?;
    let result = async {
        pool.get()
            .await?
            .batch_execute(include_str!("../../sql/schema/schema.sql"))
            .await?;
        test(&pool).await
    }
    .await;
    pool.close();
    let cleanup = admin
        .batch_execute(&format!("DROP SCHEMA {schema} CASCADE"))
        .await;
    drop(admin);
    task.await??;
    cleanup?;
    result
}

#[tokio::test]
#[ignore = "Requires TEST_DATABASE_URL for PostgreSQL 18 with CREATE SCHEMA permission"]
async fn postgres_products_owner_isolation_and_pagination() -> anyhow::Result<()> {
    with_database("products_test", exercise).await
}

fn app_user(id: Uuid) -> AppUser {
    AppUser {
        id,
        email: format!("{id}@example.test"),
        first_name: String::new(),
        last_name: String::new(),
    }
}

/// The owned-resource contract of products and variants over their PostgreSQL repositories:
/// the same checks as the module tests with fakes, now against the SQL that scopes each query
/// by its owner. The fakes prove the use cases; this proves the queries.
#[tokio::test]
#[ignore = "Requires TEST_DATABASE_URL for PostgreSQL 18 with CREATE SCHEMA permission"]
async fn postgres_products_and_variants_meet_the_owned_resource_contract() -> anyhow::Result<()> {
    with_database("contract_test", async |pool| {
        let client = pool.get().await?;
        for id in [ALICE, BOB] {
            client
                .execute(
                    "INSERT INTO users (id, first_name, last_name) VALUES ($1, 'User', '')",
                    &[&id],
                )
                .await?;
        }
        let signer = CursorSigner::from_key([22; 32]);

        let (products_pool, products_signer) = (pool.clone(), signer.clone());
        let checked =
            OwnedResource::new("/products", app_user(ALICE), app_user(BOB), move |auth| {
                products::router::endpoints(
                    PostgresProductRepository::new(products_pool.clone()),
                    products_signer.clone(),
                    auth,
                )
            })
            .create(json!({ "name": "Keyboard", "description": "Mechanical" }))
            .update(json!({ "name": "Keyboard TKL" }))
            .check()
            .await;
        ensure!(counts(&checked) == (7, 6), "{checked:#?}");

        // Each user's product, the parent of their variants.
        let mut parents = Vec::new();
        for owner in [ALICE, BOB] {
            let row = client
                .query_one(
                    "INSERT INTO products (user_id, name, description) VALUES ($1, 'Parent', '')
                     RETURNING id",
                    &[&owner],
                )
                .await?;
            parents.push(row.get::<_, Uuid>(0));
        }
        let variants_pool = pool.clone();
        let checked = OwnedResource::new(
            "/products/{product_id}/variants",
            app_user(ALICE),
            app_user(BOB),
            move |auth| {
                products::router::variant_endpoints(
                    PostgresVariantRepository::new(variants_pool.clone()),
                    signer.clone(),
                    auth,
                )
            },
        )
        .parent(parents[0], parents[1])
        .create(json!({ "name": "Spanish layout", "price_cents": 4999 }))
        .update(json!({ "price_cents": 3999 }))
        .check()
        .await;
        ensure!(counts(&checked) == (5, 5), "{checked:#?}");
        Ok(())
    })
    .await
}

/// Routes that need a user and tools checked: none of the module's was left out.
fn counts(checked: &[String]) -> (usize, usize) {
    let rest = checked
        .iter()
        .filter(|c| c.ends_with("403 unlinked"))
        .count();
    let tools = checked
        .iter()
        .filter(|c| c.contains(": needs mcp:write") || c.contains(": works with mcp:read"))
        .count();
    (rest, tools)
}
