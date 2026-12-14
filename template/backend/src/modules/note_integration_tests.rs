//! Real isolation test through HTTP, CurrentUser, repositories, and PostgreSQL, with the
//! modules composed by bootstrap's `compose`.
//! TEST_DATABASE_URL=postgres://... cargo test postgres_notes -- --ignored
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
    notes::{self, infrastructure::PostgresNoteRepository},
    users::{self, api::AppUser},
};
use crate::bootstrap::compose;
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
    let (router, openapi) = compose(
        user_repository,
        PostgresNoteRepository::new(pool.clone()),
        signer,
        auth,
    )
    .into_router()
    .split_for_parts();
    // The merged document keeps the modules; `/me` combines GET (users) and DELETE (account).
    assert!(openapi.paths.paths.contains_key("/notes"));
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

async fn create(app: &Router, owner: Uuid, title: &str, text: &str) -> anyhow::Result<Uuid> {
    let (status, body) = send(
        app,
        Method::POST,
        "/notes",
        Some(json!({"title": title, "body": text})),
    )
    .await?;
    ensure!(
        status == StatusCode::CREATED,
        "Note not created: {status} {body}"
    );
    let id = Uuid::parse_str(body["id"].as_str().context("Missing ID")?)?;
    ensure!(id.get_version_num() == 7, "ID not generated as UUIDv7");
    ensure!(body["user_id"] == owner.to_string(), "Wrong owner");
    ensure!(
        body["title"] == title.trim() && body["body"] == text.trim(),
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
            &format!("/notes?limit=2&{query}{suffix}"),
            None,
        )
        .await?;
        ensure!(status == StatusCode::OK, "Listing fails: {status}: {body}");
        let items = body["items"].as_array().context("Missing items")?;
        ensure!(items.len() <= 2, "Limit not respected");
        for row in items {
            ensure!(
                row["user_id"] == owner.to_string(),
                "Notes of another user leaked"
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
        (Method::GET, "/notes".to_owned(), None),
        (
            Method::POST,
            "/notes".to_owned(),
            Some(json!({"title":"Note", "body":"Body"})),
        ),
        (Method::GET, format!("/notes/{}", Uuid::nil()), None),
        (
            Method::PATCH,
            format!("/notes/{}", Uuid::nil()),
            Some(json!({"title":"Note"})),
        ),
        (Method::DELETE, format!("/notes/{}", Uuid::nil()), None),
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
    let own = create(&alice, ALICE, " SharedName ", " Body ").await?;
    let foreign = create(&bob, BOB, "SharedName", "PRIVATE_B").await?;
    for title in ["Alpha", "Alpha", "Beta", "50%_real", "50XXfake"] {
        create(&alice, ALICE, title, "Body").await?;
    }
    create(&alice, ALICE, &"á".repeat(100), &"ñ".repeat(2000)).await?;

    // The four SQL variants keep the scope and break ties between repeated names.
    for sort in ["id", "title"] {
        for direction in ["asc", "desc"] {
            let tie = if sort == "id" {
                String::new()
            } else {
                format!(", id {direction}")
            };
            let expected: Vec<Uuid> = client
                .query(
                    &format!(
                        "SELECT id FROM notes WHERE user_id = $1 ORDER BY {sort} {direction}{tie}"
                    ),
                    &[&ALICE],
                )
                .await?
                .iter()
                .map(|row| row.get(0))
                .collect();
            ensure!(
                collect(&alice, ALICE, &format!("sort={sort}&direction={direction}")).await?
                    == expected,
                "Wrong order: {sort} {direction}"
            );
        }
    }
    ensure!(
        collect(&bob, BOB, "sort=title&direction=asc").await? == vec![foreign],
        "The second owner is not isolated"
    );
    ensure!(
        collect(&alice, ALICE, "sort=title&direction=desc&title=ALPHA")
            .await?
            .len()
            == 2,
        "The filter is not case-insensitive"
    );
    ensure!(
        collect(&alice, ALICE, "title=%25_").await?.len() == 1,
        "Filters interpret wildcards"
    );

    for body in [
        json!({"title":"", "body":"Body"}),
        json!({"title":"Name", "body":" "}),
        json!({"title":"x".repeat(101), "body":"Body"}),
        json!({"title":"Name", "body":"x".repeat(2001)}),
        json!({"title":"Name", "body":"Body", "user_id": BOB}),
        json!({"title":"Title", "body":"Body", "owner_id": BOB}),
        json!({"title":"Two\nlines", "body":"Body"}),
        json!({"title":"Name", "body":"Tab\tseparated"}),
        json!({"title":"Name", "body":"Bell\u{7}"}),
    ] {
        ensure!(
            send(&alice, Method::POST, "/notes", Some(body)).await?.0
                == StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid input accepted"
        );
    }
    for query in [
        format!("user_id={BOB}"),
        "sort=user_id".to_owned(),
        "sort=id%3BDROP%20TABLE%20notes".to_owned(),
    ] {
        ensure!(
            send(&alice, Method::GET, &format!("/notes?{query}"), None)
                .await?
                .0
                == StatusCode::BAD_REQUEST,
            "Disallowed query field"
        );
    }
    ensure!(
        send(&alice, Method::GET, "/notes?title=%00", None).await?.0
            == StatusCode::UNPROCESSABLE_ENTITY,
        "A filter with NUL reaches PostgreSQL"
    );

    let (_, first) = send(&alice, Method::GET, "/notes?limit=1", None).await?;
    let cursor = first["next_cursor"].as_str().context("Missing cursor")?;
    let (status, body) = send(
        &bob,
        Method::GET,
        &format!("/notes?limit=1&after={cursor}"),
        None,
    )
    .await?;
    ensure!(
        status == StatusCode::BAD_REQUEST && body["code"] == "invalid_cursor",
        "A cursor can be reused across users"
    );
    // Reading and changing one note: the owner is part of the SQL condition.
    let (status, body) = send(&alice, Method::GET, &format!("/notes/{own}"), None).await?;
    ensure!(
        status == StatusCode::OK
            && body["title"] == "SharedName"
            && body["user_id"] == json!(ALICE),
        "Reading an owned note failed: {status} {body}"
    );
    ensure!(
        send(&alice, Method::GET, &format!("/notes/{foreign}"), None)
            .await?
            .0
            == StatusCode::NOT_FOUND,
        "Reading another user's note is allowed"
    );
    let (status, body) = send(
        &alice,
        Method::PATCH,
        &format!("/notes/{own}"),
        Some(json!({"body": " Changed "})),
    )
    .await?;
    ensure!(
        status == StatusCode::OK && body["title"] == "SharedName" && body["body"] == "Changed",
        "A partial update must change only the fields sent: {status} {body}"
    );
    let (status, body) = send(
        &alice,
        Method::PATCH,
        &format!("/notes/{own}"),
        Some(json!({"body": " First line\r\n\r\nThird line\r"})),
    )
    .await?;
    ensure!(
        status == StatusCode::OK && body["body"] == "First line\n\nThird line",
        "A multi-line body must keep its line breaks as line feeds: {status} {body}"
    );
    let (_, body) = send(&alice, Method::GET, &format!("/notes/{own}"), None).await?;
    ensure!(
        body["body"] == "First line\n\nThird line",
        "A multi-line body must be stored as sent: {body}"
    );
    ensure!(
        send(
            &alice,
            Method::PATCH,
            &format!("/notes/{own}"),
            Some(json!({"body": "Bell\u{7}"}))
        )
        .await?
        .0 == StatusCode::UNPROCESSABLE_ENTITY,
        "A control character other than a line break must be rejected"
    );
    ensure!(
        send(
            &alice,
            Method::PATCH,
            &format!("/notes/{foreign}"),
            Some(json!({"title": "Taken"})),
        )
        .await?
        .0 == StatusCode::NOT_FOUND,
        "Changing another user's note is allowed"
    );
    let foreign_unchanged: bool = client
        .query_one(
            "SELECT title = 'SharedName' AND body = 'PRIVATE_B' FROM notes WHERE id = $1",
            &[&foreign],
        )
        .await?
        .get(0);
    ensure!(foreign_unchanged, "Another user's attempt changed the note");

    ensure!(
        send(&alice, Method::DELETE, &format!("/notes/{foreign}"), None)
            .await?
            .0
            == StatusCode::NOT_FOUND,
        "Deleting another user's notes is allowed"
    );
    ensure!(
        send(
            &alice,
            Method::DELETE,
            &format!("/notes/{}", Uuid::nil()),
            None
        )
        .await?
        .0 == StatusCode::NOT_FOUND,
        "Errors reveal existence"
    );
    ensure!(
        send(&alice, Method::DELETE, &format!("/notes/{own}"), None)
            .await?
            .0
            == StatusCode::NO_CONTENT,
        "Deleting an owned note is not allowed"
    );
    ensure!(
        send(&alice, Method::DELETE, &format!("/notes/{own}"), None)
            .await?
            .0
            == StatusCode::NOT_FOUND,
        "Wrong repeated deletion"
    );
    let foreign_still_exists: bool = client
        .query_one(
            "SELECT EXISTS (SELECT 1 FROM notes WHERE id = $1 AND user_id = $2)",
            &[&foreign, &BOB],
        )
        .await?
        .get(0);
    ensure!(
        foreign_still_exists,
        "Another user's attempt deleted the note"
    );
    drop(client);
    account_deletion(pool).await
}

async fn notes_of(pool: &Pool, owner: Uuid) -> anyhow::Result<i64> {
    Ok(pool
        .get()
        .await?
        .query_one("SELECT count(*) FROM notes WHERE user_id = $1", &[&owner])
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

/// `DELETE /me` (`account` module) over the three real modules. The
/// deletion is two steps, each atomic within its module: tests the intermediate state, the
/// conflict caused by a note created between them, and that repeating it completes it.
async fn account_deletion(pool: &Pool) -> anyhow::Result<()> {
    let alice = app(pool, Some("alice"));
    let alice_notes = notes_of(pool, ALICE).await?;
    let bob_notes = notes_of(pool, BOB).await?;
    ensure!(
        alice_notes > 0 && bob_notes > 0,
        "The scenario needs notes of both users"
    );
    let (status, me) = send(&alice, Method::GET, "/me", None).await?;
    ensure!(
        status == StatusCode::OK && me["id"] == ALICE.to_string(),
        "GET /me (users) does not coexist with DELETE /me (account): {status}"
    );
    ensure!(
        send(&app(pool, None), Method::DELETE, "/me", None).await?.0 == StatusCode::UNAUTHORIZED,
        "Deletion does not require authentication"
    );

    // Another request creates a note between the two steps: the FK prevents deleting the user.
    pool.get()
        .await?
        .batch_execute(&format!(
            "CREATE FUNCTION recreate_alice_note() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN
                 INSERT INTO notes (user_id, title, body) VALUES ('{ALICE}', 'New', '');
                 RETURN NULL;
             END $$;
             CREATE TRIGGER recreate_alice_note AFTER DELETE ON notes
             FOR EACH STATEMENT EXECUTE FUNCTION recreate_alice_note();"
        ))
        .await?;
    let (status, body) = send(&alice, Method::DELETE, "/me", None).await?;
    ensure!(
        status == StatusCode::CONFLICT && body["code"] == "user_in_use",
        "A note created during the deletion must return 409 user_in_use: {status} {body}"
    );
    ensure!(
        user_exists(pool, ALICE).await? && notes_of(pool, ALICE).await? == 1,
        "The user must still exist with the new note"
    );
    pool.get()
        .await?
        .batch_execute(
            "DROP TRIGGER recreate_alice_note ON notes; DROP FUNCTION recreate_alice_note();",
        )
        .await?;

    // The second step fails: accepted intermediate state, with the user and no notes.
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
        notes_of(pool, ALICE).await? == 0 && user_exists(pool, ALICE).await?,
        "After the second step fails, the user must remain with no notes"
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
        notes_of(pool, ALICE).await? == 0,
        "Notes of the account remain"
    );
    ensure!(
        notes_of(pool, BOB).await? == bob_notes && user_exists(pool, BOB).await?,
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
async fn postgres_notes_owner_isolation_and_pagination() -> anyhow::Result<()> {
    with_database("notes_test", exercise).await
}

fn app_user(id: Uuid) -> AppUser {
    AppUser {
        id,
        email: format!("{id}@example.test"),
        first_name: String::new(),
        last_name: String::new(),
    }
}

/// The owned-resource contract of notes over their PostgreSQL repository:
/// the same checks as the module tests with fakes, now against the SQL that scopes each query
/// by its owner. The fakes prove the use cases; this proves the queries.
#[tokio::test]
#[ignore = "Requires TEST_DATABASE_URL for PostgreSQL 18 with CREATE SCHEMA permission"]
async fn postgres_notes_meet_the_owned_resource_contract() -> anyhow::Result<()> {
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

        let pool = pool.clone();
        let checked = OwnedResource::new("/notes", app_user(ALICE), app_user(BOB), move |auth| {
            notes::router::endpoints(
                PostgresNoteRepository::new(pool.clone()),
                signer.clone(),
                auth,
            )
        })
        .create(json!({ "title": "Groceries", "body": "Milk" }))
        .update(json!({ "title": "Groceries for Friday" }))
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
