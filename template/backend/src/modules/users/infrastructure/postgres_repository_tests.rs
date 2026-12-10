//! Real tests in a temporary schema, without modifying the existing tables.
//! TEST_DATABASE_URL=postgres://... cargo test postgres_users -- --ignored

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
use wx_api::axum::{
    body::{Body, to_bytes},
    http::Request,
};

use super::{PostgresUserRepository, UserMetrics};
use crate::modules::users::{
    domain::repository::{UserDeletion, UserRepository},
    router,
};
use wx_api::auth::{AuthIdentity, AuthProfile, AuthService, AuthenticationProvider, UserResolver};
use wx_api::http::ApiError;
use wx_api::metrics::testing::TestMetrics;
use wx_api::tracing_subscriber::{Layer, layer::Context, layer::SubscriberExt as _};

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
        _: &wx_api::axum::http::request::Parts,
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
        AuthService::new(FixedIdentity(identity.clone()), repository.clone()),
    )
    .into_router()
    .split_for_parts();
    let spans = RecordedSpans::default();
    let response = {
        let _guard = tracing::subscriber::set_default(
            wx_api::tracing_subscriber::registry().with(spans.clone()),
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

    Ok(())
}

/// Deletion reports a missing user; a user still referenced by another module's rows is
/// checked in `note_integration_tests`, which owns those rows.
async fn exercise_deletion(repository: &PostgresUserRepository, pool: &Pool) -> anyhow::Result<()> {
    let client = pool.get().await?;
    let id = Uuid::from_u128(5);
    client
        .execute(
            "INSERT INTO users (id, first_name, last_name) VALUES ($1, 'Delete', 'Me')",
            &[&id],
        )
        .await?;
    ensure!(
        repository.delete(id).await? == UserDeletion::Deleted,
        "The user must be deleted"
    );
    ensure!(
        repository.delete(id).await? == UserDeletion::NotFound,
        "A deleted user is not found"
    );
    Ok(())
}

async fn exercise(
    repository: &PostgresUserRepository,
    pool: &Pool,
    metrics: &TestMetrics,
) -> anyhow::Result<()> {
    let client = pool.get().await?;
    for (index, first_name) in ["Ana", "Luis"].into_iter().enumerate() {
        client
            .execute(
                "INSERT INTO users (id, first_name, last_name) VALUES ($1, $2, '')",
                &[&Uuid::from_u128(index as u128 + 1), &first_name],
            )
            .await?;
    }
    exercise_identity(repository, pool).await?;
    exercise_provisioning(repository, pool, metrics).await?;
    exercise_deletion(repository, pool).await
}

#[tokio::test]
#[ignore = "Requires TEST_DATABASE_URL for PostgreSQL 18 with CREATE SCHEMA permission"]
async fn postgres_users_identity_provisioning_and_deletion() -> anyhow::Result<()> {
    let url = std::env::var("TEST_DATABASE_URL").context("Set TEST_DATABASE_URL")?;
    let (admin, connection) = tokio_postgres::connect(&url, NoTls).await?;
    let connection_task = tokio::spawn(connection);
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let schema = format!("users_test_{unique}");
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
