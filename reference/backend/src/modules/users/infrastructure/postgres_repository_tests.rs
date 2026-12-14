//! Real tests in a temporary schema, without modifying the existing tables.
//! TEST_DATABASE_URL=postgres://... cargo test postgres_cursor -- --ignored

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use anyhow::{Context as _, ensure};
use deadpool_postgres::{Manager, Pool};
use serde_json::Value;
use tokio_postgres::NoTls;
use tower::ServiceExt;
use uuid::Uuid;
use wernyx::axum::{
    body::{Body, to_bytes},
    http::Request,
};

use super::{PostgresUserRepository, UserMetrics};
use crate::modules::users::infrastructure::PostgresProfileRepository;
use crate::modules::users::{
    domain::{
        model::{Language, NewUser, ProfileChanges},
        repository::{UserDeletion, UserRepository},
    },
    router,
};
use wernyx::auth::{AuthIdentity, AuthProfile, AuthService, AuthenticationProvider, UserResolver};
use wernyx::http::ApiError;
use wernyx::metrics::testing::TestMetrics;
use wernyx::tracing_subscriber::{Layer, layer::Context, layer::SubscriberExt as _};
use wernyx_resource::{
    Owner,
    singular::{Get as _, Update as _},
};

/// Spans created during a test, with the fields that received a value. Enough to check the
/// instrumentation without exporting traces.
#[derive(Clone, Default, Debug)]
struct RecordedSpans(Arc<Mutex<HashMap<u64, Span>>>);

/// Span name and its fields with a value.
type Span = (&'static str, Vec<(String, String)>);

impl RecordedSpans {
    fn field(&self, span: &str, field: &str) -> Option<String> {
        let spans = self.0.lock().unwrap();
        spans
            .values()
            .filter(|(name, _)| *name == span)
            .flat_map(|(_, fields)| fields)
            .find(|(name, _)| name == field)
            .map(|(_, value)| value.clone())
    }

    fn contains(&self, span: &str) -> bool {
        self.0
            .lock()
            .unwrap()
            .values()
            .any(|(name, _)| *name == span)
    }

    fn any_value(&self, check: impl Fn(&str) -> bool) -> bool {
        let spans = self.0.lock().unwrap();
        spans
            .values()
            .flat_map(|(_, fields)| fields)
            .any(|(_, value)| check(value))
    }
}

struct Fields<'a>(&'a mut Vec<(String, String)>);

impl tracing::field::Visit for Fields<'_> {
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        self.0.push((field.name().to_owned(), value.to_owned()));
    }

    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        self.0.push((field.name().to_owned(), format!("{value:?}")));
    }
}

impl<S: tracing::Subscriber> Layer<S> for RecordedSpans {
    fn on_new_span(
        &self,
        attributes: &tracing::span::Attributes<'_>,
        id: &tracing::span::Id,
        _: Context<'_, S>,
    ) {
        let mut fields = Vec::new();
        attributes.record(&mut Fields(&mut fields));
        let name = attributes.metadata().name();
        self.0.lock().unwrap().insert(id.into_u64(), (name, fields));
    }

    fn on_record(
        &self,
        id: &tracing::span::Id,
        values: &tracing::span::Record<'_>,
        _: Context<'_, S>,
    ) {
        if let Some((_, fields)) = self.0.lock().unwrap().get_mut(&id.into_u64()) {
            values.record(&mut Fields(fields));
        }
    }
}

struct FixedIdentity(AuthIdentity);

impl AuthenticationProvider for FixedIdentity {
    async fn authenticate(
        &self,
        _: &wernyx::axum::http::request::Parts,
    ) -> Result<Option<AuthIdentity>, ApiError> {
        Ok(Some(self.0.clone()))
    }
}

async fn exercise_identity(repository: &PostgresUserRepository, pool: &Pool) -> anyhow::Result<()> {
    let client = pool.get().await?;
    let identity = AuthIdentity::new("https://auth.example.test", "external-user-1", None).unwrap();
    ensure!(
        repository.resolve(&identity).await?.is_none(),
        "Without a complete profile, no account must be created or linked"
    );
    client
        .execute(
            "UPDATE users SET email = $1, auth_issuer = $2, auth_subject = $3 WHERE id = $4",
            &[
                &"local@example.test",
                &identity.issuer,
                &identity.subject,
                &Uuid::from_u128(1),
            ],
        )
        .await?;
    let hydrated = repository
        .resolve(&identity)
        .await?
        .context("Missing linked user")?;
    ensure!(
        hydrated.id == Uuid::from_u128(1)
            && hydrated.email == "local@example.test"
            && hydrated.first_name == "Ana",
        "Local user not hydrated"
    );
    let other_issuer =
        AuthIdentity::new("https://other.example.test", identity.subject.clone(), None).unwrap();
    ensure!(
        repository.resolve(&other_issuer).await?.is_none(),
        "The subject is not global across issuers"
    );
    let hostile = AuthIdentity::new(identity.issuer.clone(), "' OR TRUE --", None).unwrap();
    ensure!(
        repository.resolve(&hostile).await?.is_none(),
        "The identity must be linked by exact parameters"
    );
    let duplicate = client
        .execute(
            "UPDATE users SET email = $1, auth_issuer = $2, auth_subject = $3 WHERE id = $4",
            &[
                &"local@example.test",
                &identity.issuer,
                &identity.subject,
                &Uuid::from_u128(2),
            ],
        )
        .await;
    ensure!(duplicate.is_err(), "The issuer/subject link must be unique");

    let (app, _) = router::endpoints(
        repository.clone(),
        wernyx::pagination::CursorSigner::from_key([9; 32]),
        AuthService::new(FixedIdentity(identity), repository.clone()),
    )
    .into_router()
    .split_for_parts();
    let response = app
        .oneshot(Request::builder().uri("/me").body(Body::empty())?)
        .await?;
    ensure!(
        response.status().is_success(),
        "CurrentUser fails with the PostgreSQL repository"
    );
    let body: Value = serde_json::from_slice(&to_bytes(response.into_body(), 4096).await?)?;
    ensure!(
        body["id"] == Uuid::from_u128(1).to_string() && body["email"] == "local@example.test",
        "The identity does not return the local profile"
    );

    Ok(())
}

async fn exercise_provisioning(
    repository: &PostgresUserRepository,
    pool: &Pool,
    metrics: &TestMetrics,
) -> anyhow::Result<()> {
    let client = pool.get().await?;
    // The profile matches the email of an earlier user: it must not be linked by it.
    let identity = AuthIdentity::new(
        "https://auth.example.test",
        "auto-provisioned",
        Some(AuthProfile::new("Full Name", "local@example.test").unwrap()),
    )
    .unwrap();
    let (app, _) = router::endpoints(
        repository.clone(),
        wernyx::pagination::CursorSigner::from_key([9; 32]),
        AuthService::new(FixedIdentity(identity.clone()), repository.clone()),
    )
    .into_router()
    .split_for_parts();
    let spans = RecordedSpans::default();
    let response = {
        let _guard = tracing::subscriber::set_default(
            wernyx::tracing_subscriber::registry().with(spans.clone()),
        );
        app.oneshot(Request::builder().uri("/me").body(Body::empty())?)
            .await?
    };
    ensure!(
        response.status().is_success(),
        "CurrentUser does not provision the new identity"
    );
    ensure!(
        spans.field("users.resolve", "user.resolution").as_deref() == Some("provisioned"),
        "users.resolve must record the provisioning result: {spans:?}"
    );
    ensure!(
        spans.contains("users.provision"),
        "Provisioning must have its own span: {spans:?}"
    );
    ensure!(
        !spans.any_value(|value| {
            ["local@example.test", "auto-provisioned", "Full Name"]
                .iter()
                .any(|private| value.contains(private))
        }),
        "Spans must not record email, subject, or name: {spans:?}"
    );
    ensure!(
        metrics.total("users.provisioned") == 1.0,
        "Automatic provisioning must record users.provisioned"
    );
    let body: Value = serde_json::from_slice(&to_bytes(response.into_body(), 4096).await?)?;
    let id = Uuid::parse_str(
        body["id"]
            .as_str()
            .context("Missing id of the provisioned user")?,
    )?;
    ensure!(
        id.get_version_num() == 7 && id != Uuid::from_u128(1),
        "Must generate an independent UUIDv7, without linking by email"
    );
    ensure!(
        body["first_name"] == "Full Name"
            && body["last_name"] == ""
            && body["email"] == "local@example.test",
        "The name/email mapping was not applied"
    );
    let public = repository
        .find_by_id(id)
        .await?
        .context("Missing created user")?;
    ensure!(
        public.first_name == "Full Name" && public.last_name.is_empty(),
        "The public record must keep the provisioned name and the empty last name"
    );

    let mut changed = identity.clone();
    changed.profile = Some(AuthProfile::new("Other Name", "new@example.test").unwrap());
    let existing = repository
        .resolve(&changed)
        .await?
        .context("Missing existing user")?;
    ensure!(
        existing.id == id
            && existing.first_name == "Full Name"
            && existing.email == "local@example.test",
        "The token must not overwrite the existing profile"
    );
    changed.profile = None;
    ensure!(
        repository.resolve(&changed).await?.is_some(),
        "A linked identity does not need to provide the profile again"
    );
    ensure!(
        metrics.total("users.provisioned") == 1.0,
        "Resolving an existing account is not a provisioning"
    );

    let mut other = identity;
    other.issuer = "https://other.example.test".into();
    let distinct = repository
        .resolve(&other)
        .await?
        .context("Missing provisioning in another issuer")?;
    ensure!(
        distinct.id != id,
        "Must not share an account between issuers with the same subject"
    );

    // All concurrent requests must get the same account and the winning profile.
    let mut tasks = Vec::new();
    let barrier = std::sync::Arc::new(tokio::sync::Barrier::new(12));
    for index in 0..12 {
        let repository = repository.clone();
        let barrier = barrier.clone();
        tasks.push(tokio::spawn(async move {
            let identity = AuthIdentity::new(
                "https://auth.example.test",
                "concurrent-provision",
                Some(
                    AuthProfile::new(
                        format!("Concurrent {index}"),
                        format!("concurrent{index}@example.test"),
                    )
                    .unwrap(),
                ),
            )
            .unwrap();
            barrier.wait().await;
            repository
                .resolve(&identity)
                .await?
                .context("Missing concurrent provisioning")
        }));
    }
    let mut winner = None;
    for task in tasks {
        let user = task.await??;
        let profile = (user.id, user.first_name, user.email);
        if let Some(winner) = &winner {
            ensure!(
                &profile == winner,
                "Concurrent provisioning duplicates or overwrites the winning profile"
            );
        } else {
            winner = Some(profile);
        }
    }
    let count: i64 = client
        .query_one(
            "SELECT count(*) FROM users WHERE auth_issuer = $1 AND auth_subject = $2",
            &[&"https://auth.example.test", &"concurrent-provision"],
        )
        .await?
        .get(0);
    ensure!(count == 1, "More than one user per identity");
    // Another issuer (1) and the race of 12 requests (1): only the winning statement counts.
    ensure!(
        metrics.total("users.provisioned") == 3.0,
        "A concurrent provisioning must be counted only once"
    );
    // The race does not always reach the INSERT: check directly that the losing statement
    // returns `inserted = false`, which is what prevents counting it.
    for (subject, expected) in [("flag-new", true), ("flag-new", false)] {
        let inserted = database::queries::users::provision_user_by_identity()
            .bind(
                &client,
                &"Name",
                &"flag@example.test",
                &"https://auth.example.test",
                &subject,
            )
            .map(|row| row.inserted)
            .one()
            .await?;
        ensure!(
            inserted == expected,
            "inserted must distinguish provisioning from the existing row"
        );
    }

    // Several empty last names must not break continuation by last_name.
    for direction in ["asc", "desc"] {
        let ids = collect_pages(
            repository,
            &format!("first_name=Concurrent&sort=last_name&direction={direction}"),
        )
        .await?;
        ensure!(ids.len() == 1, "Pagination of the empty last name fails");
        let ids =
            collect_pages(repository, &format!("sort=last_name&direction={direction}")).await?;
        ensure!(
            ids.contains(&id) && ids.contains(&distinct.id),
            "Navigation with several empty last names fails"
        );
    }
    Ok(())
}

async fn page(repository: &PostgresUserRepository, query: &str) -> anyhow::Result<Value> {
    let (app, _) = router::endpoints(
        repository.clone(),
        wernyx::pagination::CursorSigner::from_key([9; 32]),
        wernyx::auth::testing::anonymous(),
    )
    .into_router()
    .split_for_parts();
    let response = app
        .oneshot(
            Request::builder()
                .uri(format!("/users?{query}"))
                .body(Body::empty())?,
        )
        .await?;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await?;
    let body: Value = serde_json::from_slice(&bytes)?;
    ensure!(status.is_success(), "{query}: {status}: {body}");
    Ok(body)
}

async fn collect_pages(
    repository: &PostgresUserRepository,
    query: &str,
) -> anyhow::Result<Vec<Uuid>> {
    let mut after = None;
    let mut ids = Vec::new();
    for _ in 0..20 {
        let suffix = after
            .as_ref()
            .map(|cursor| format!("&after={cursor}"))
            .unwrap_or_default();
        let body = page(repository, &format!("limit=2&{query}{suffix}")).await?;
        let items = body["items"].as_array().context("items is not an array")?;
        ensure!(items.len() <= 2, "The limit is not respected");
        for item in items {
            let id = Uuid::parse_str(item["id"].as_str().context("Missing id")?)?;
            ensure!(!ids.contains(&id), "User repeated across pages: {id}");
            ids.push(id);
        }
        if body["has_more"] == false {
            ensure!(
                body["next_cursor"].is_null(),
                "The last page must not have a cursor"
            );
            return Ok(ids);
        }
        ensure!(items.len() == 2, "Incomplete intermediate page");
        after = Some(
            body["next_cursor"]
                .as_str()
                .context("Missing cursor")?
                .to_owned(),
        );
    }
    anyhow::bail!("Pagination does not end")
}

async fn exercise(
    repository: &PostgresUserRepository,
    pool: &Pool,
    metrics: &TestMetrics,
) -> anyhow::Result<()> {
    let client = pool.get().await?;
    for (index, (first_name, last_name)) in [
        ("Ana", "García"),
        ("Ana", "García"),
        ("Ana", "López"),
        ("ana", "Pérez"),
        ("Luis", "García"),
        ("50%_Ana", "Literal"),
        ("50XXAna", "Literal"),
        ("Zoe", "Final"),
    ]
    .into_iter()
    .enumerate()
    {
        client
            .execute(
                "INSERT INTO users (id, first_name, last_name) VALUES ($1, $2, $3)",
                &[&Uuid::from_u128(index as u128 + 1), &first_name, &last_name],
            )
            .await?;
    }
    exercise_identity(repository, pool).await?;
    // Compare the six variants with PostgreSQL's ordering, including its collation.
    for sort in ["id", "first_name", "last_name"] {
        for direction in ["asc", "desc"] {
            let query = format!("sort={sort}&direction={direction}");
            let tie_breaker = if sort == "id" {
                String::new()
            } else {
                format!(", id {direction}")
            };
            let expected: Vec<Uuid> = client
                .query(
                    &format!("SELECT id FROM users ORDER BY {sort} {direction}{tie_breaker}"),
                    &[],
                )
                .await?
                .iter()
                .map(|row| row.get(0))
                .collect();
            let actual = collect_pages(repository, &query).await?;
            ensure!(
                actual == expected,
                "Wrong ordering or cursor: {query}: {actual:?} != {expected:?}"
            );
        }
    }
    ensure!(
        collect_pages(
            repository,
            "sort=id&direction=asc&first_name=ANA&last_name=gar"
        )
        .await?
            == vec![Uuid::from_u128(1), Uuid::from_u128(2)],
        "Filters must be combined with AND and be case-insensitive"
    );
    ensure!(
        collect_pages(repository, "first_name=0%25_&sort=last_name&direction=desc").await?
            == vec![Uuid::from_u128(6)],
        "Percent and underscore must be literal"
    );
    ensure!(
        collect_pages(repository, "first_name=Nonexistent")
            .await?
            .is_empty(),
        "Filter without results"
    );
    let filtered =
        collect_pages(repository, "first_name=ana&sort=first_name&direction=desc").await?;
    ensure!(
        filtered.len() == 6,
        "The filter must be kept throughout navigation"
    );

    // The cursor does not depend on the anchor row still existing.
    let first = page(repository, "limit=2&sort=id&direction=asc").await?;
    let token = first["next_cursor"]
        .as_str()
        .context("Missing initial cursor")?;
    client
        .execute(
            "DELETE FROM users WHERE id = $1 OR id = $2",
            &[&Uuid::from_u128(2), &Uuid::from_u128(3)],
        )
        .await?;
    for id in [0_u128, 9] {
        client
            .execute(
                "INSERT INTO users (id, first_name, last_name) VALUES ($1, 'New', 'User')",
                &[&Uuid::from_u128(id)],
            )
            .await?;
    }
    let next = page(
        repository,
        &format!("limit=2&sort=id&direction=asc&after={token}"),
    )
    .await?;
    ensure!(
        next["items"][0]["id"] == Uuid::from_u128(4).to_string(),
        "Deleting the anchor alters the cursor"
    );
    ensure!(
        next["items"][1]["id"] == Uuid::from_u128(5).to_string(),
        "OFFSET or wrong skip"
    );
    // Walking from the original initial position must not include the new earlier ID.
    let mut token = token.to_owned();
    let mut remaining = Vec::new();
    loop {
        let body = page(
            repository,
            &format!("limit=2&sort=id&direction=asc&after={token}"),
        )
        .await?;
        for item in body["items"].as_array().context("Missing items")? {
            remaining.push(Uuid::parse_str(item["id"].as_str().context("Missing id")?)?);
        }
        if body["has_more"] == false {
            break;
        }
        token = body["next_cursor"]
            .as_str()
            .context("Missing cursor")?
            .to_owned();
    }
    ensure!(
        remaining == (4..=9).map(Uuid::from_u128).collect::<Vec<_>>(),
        "Inserts/deletes cause skips or duplicates"
    );
    exercise_provisioning(repository, pool, metrics).await?;
    exercise_search_fallback(repository, pool).await?;
    exercise_profiles(repository, pool).await
}

/// The profile is created with the user, by both statements that create one, changed by its
/// owner only, and deleted with the user.
async fn exercise_profiles(repository: &PostgresUserRepository, pool: &Pool) -> anyhow::Result<()> {
    let profiles = PostgresProfileRepository::new(pool.clone());
    let owner = |id| {
        Owner::of(&crate::modules::users::api::AppUser {
            id,
            email: String::new(),
            first_name: String::new(),
            last_name: String::new(),
        })
    };

    let created = repository
        .create(&NewUser {
            first_name: "Profile".into(),
            last_name: "Owner".into(),
        })
        .await?;
    let profile = profiles
        .get(owner(created.id))
        .await?
        .context("POST /users must create the profile")?;
    ensure!(
        profile.bio.is_empty() && profile.language == Language::En,
        "A new profile has the defaults: {profile:?}"
    );

    let identity = AuthIdentity::new(
        "https://auth.example.test",
        "profile-provisioned",
        Some(AuthProfile::new("Provisioned", "provisioned@example.test").unwrap()),
    )
    .unwrap();
    let provisioned = repository
        .resolve(&identity)
        .await?
        .context("Missing provisioned user")?;
    ensure!(
        profiles.get(owner(provisioned.id)).await?.is_some(),
        "Provisioning must create the profile"
    );
    // A second access finds the user and keeps its profile.
    repository.resolve(&identity).await?;

    let changed = profiles
        .update(
            owner(created.id),
            &ProfileChanges {
                bio: Some("Backend developer".into()),
                language: Some(Language::Es),
            },
        )
        .await?
        .context("The owner's profile must be updated")?;
    ensure!(
        changed.bio == "Backend developer" && changed.language == Language::Es,
        "The changes were not applied: {changed:?}"
    );
    let kept = profiles
        .update(
            owner(created.id),
            &ProfileChanges {
                bio: None,
                language: None,
            },
        )
        .await?
        .context("Missing profile")?;
    ensure!(kept == changed, "Fields left out keep their value");
    let untouched = profiles
        .get(owner(provisioned.id))
        .await?
        .context("Missing profile")?;
    ensure!(
        untouched.bio.is_empty(),
        "Another user's profile must not change"
    );
    // A user created before profiles has none: 404, nothing created by the update.
    ensure!(
        profiles.get(owner(Uuid::from_u128(3))).await?.is_none()
            && profiles
                .update(
                    owner(Uuid::from_u128(3)),
                    &ProfileChanges {
                        bio: Some("x".into()),
                        language: None,
                    },
                )
                .await?
                .is_none(),
        "A user without a profile must get none"
    );
    let invalid = pool
        .get()
        .await?
        .execute(
            "UPDATE profiles SET language = 'fr' WHERE user_id = $1",
            &[&created.id],
        )
        .await;
    ensure!(invalid.is_err(), "Only known languages can be stored");

    ensure!(
        repository.delete(created.id).await? == UserDeletion::Deleted,
        "A user whose only dependent is its profile can be deleted"
    );
    ensure!(
        profiles.get(owner(created.id)).await?.is_none(),
        "Deleting the user deletes its profile"
    );
    Ok(())
}

/// More rows than `SEARCH_SCAN_BUDGET` ahead of the matches: the ordered scan exhausts the
/// budget and the page comes from the trigram index. The result must be identical to the
/// reference query in every variant and page.
async fn exercise_search_fallback(
    repository: &PostgresUserRepository,
    pool: &Pool,
) -> anyhow::Result<()> {
    let client = pool.get().await?;
    let filler = i32::try_from(wernyx::pagination::SEARCH_SCAN_BUDGET)? + 500;
    client
        .execute(
            "INSERT INTO users (first_name, last_name)
             SELECT 'Filler ' || g, 'Surname ' || g FROM generate_series(1, $1) g",
            &[&filler],
        )
        .await?;
    // Rare matches at the end of each field's ascending order (and of the UUIDv7s).
    client
        .batch_execute(
            "INSERT INTO users (first_name, last_name)
             SELECT 'Zz sapphire ' || g, 'Zz final ' || g FROM generate_series(1, 5) g",
        )
        .await?;
    for (filters, condition) in [
        (
            "first_name=sapphire",
            "strpos(lower(first_name), 'sapphire') > 0",
        ),
        ("last_name=final", "strpos(lower(last_name), 'final') > 0"),
        (
            "first_name=sapphire&last_name=final",
            "strpos(lower(first_name), 'sapphire') > 0 AND strpos(lower(last_name), 'final') > 0",
        ),
    ] {
        for sort in ["id", "first_name", "last_name"] {
            for direction in ["asc", "desc"] {
                let tie_breaker = if sort == "id" {
                    String::new()
                } else {
                    format!(", id {direction}")
                };
                let expected: Vec<Uuid> = client
                    .query(
                        &format!(
                            "SELECT id FROM users WHERE {condition} \
                             ORDER BY {sort} {direction}{tie_breaker}"
                        ),
                        &[],
                    )
                    .await?
                    .iter()
                    .map(|row| row.get(0))
                    .collect();
                let query = format!("{filters}&sort={sort}&direction={direction}");
                let actual = collect_pages(repository, &query).await?;
                ensure!(
                    !expected.is_empty() && actual == expected,
                    "Wrong trigram fallback search: {query}: {actual:?} != {expected:?}"
                );
            }
        }
    }
    Ok(())
}

#[tokio::test]
#[ignore = "Requires TEST_DATABASE_URL for PostgreSQL 18 with CREATE SCHEMA permission"]
async fn postgres_cursor_pagination_and_filters() -> anyhow::Result<()> {
    let url = std::env::var("TEST_DATABASE_URL").context("Set TEST_DATABASE_URL")?;
    let (admin, connection) = tokio_postgres::connect(&url, NoTls).await?;
    let connection_task = tokio::spawn(connection);
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let schema = format!("pagination_test_{unique}");
    crate::modules::test_database_tests::create_schema(&admin, &schema).await?;
    let mut config: tokio_postgres::Config = url.parse()?;
    config.options(format!("-c search_path={schema}"));
    let pool = Pool::builder(Manager::new(config, NoTls))
        .max_size(4)
        .build()?;
    let metrics = TestMetrics::new();
    let repository = PostgresUserRepository::new(pool.clone(), UserMetrics::new(&metrics.meter()));
    let result = async {
        pool.get()
            .await?
            .batch_execute(include_str!("../../../../sql/schema/schema.sql"))
            .await?;
        exercise(&repository, &pool, &metrics).await
    }
    .await;
    pool.close();
    let cleanup = admin
        .batch_execute(&format!("DROP SCHEMA {schema} CASCADE"))
        .await;
    drop(admin);
    connection_task.await??;
    cleanup?;
    result
}
