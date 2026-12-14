//! The contract the application publishes: its OpenAPI document and its MCP tools, compared with
//! `contract/openapi.json` and `contract/mcp-tools.json`.
//!
//! A change to either is a change for clients and agents, so it shows up in the review as a diff
//! of those files. After an intended change, regenerate them with
//! `UPDATE_CONTRACT=1 cargo test --all-features contract` and review the diff.

use std::path::Path;

use deadpool_postgres::{Manager, Pool};
use serde_json::Value;
use tokio_postgres::NoTls;
use tower::ServiceExt;
use uuid::Uuid;
use wernyx::{
    Application,
    axum::{
        body::{Body, to_bytes},
        http::Request,
    },
    mcp::{Endpoints, testing::McpTestClient},
    pagination::CursorSigner,
};

use super::compose;
use crate::modules::{
    products::infrastructure::{PostgresProductRepository, PostgresVariantRepository},
    users::{
        api::AppUser,
        infrastructure::{PostgresProfileRepository, PostgresUserRepository, UserMetrics},
    },
};

/// The real composition over a pool that never connects: describing the contract needs no
/// database.
fn endpoints() -> Endpoints<AppUser> {
    let config: tokio_postgres::Config = "postgres://contract@localhost/contract".parse().unwrap();
    let pool = Pool::builder(Manager::new(config, NoTls))
        .max_size(1)
        .build()
        .unwrap();
    let metrics = UserMetrics::new(&wernyx::metrics::meter("users"));
    compose(
        PostgresUserRepository::new(pool.clone(), metrics),
        PostgresProfileRepository::new(pool.clone()),
        PostgresProductRepository::new(pool.clone()),
        PostgresVariantRepository::new(pool),
        CursorSigner::from_key([0; 32]),
        wernyx::auth::testing::anonymous(),
    )
}

fn assert_matches_contract(file: &str, actual: &Value) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("contract")
        .join(file);
    let actual = format!("{}\n", serde_json::to_string_pretty(actual).unwrap());
    if std::env::var_os("UPDATE_CONTRACT").is_some() {
        std::fs::write(&path, &actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        expected == actual,
        "contract/{file} differs from what the application publishes; if the change is \
         intended, run `UPDATE_CONTRACT=1 cargo test --all-features contract` and review the diff"
    );
}

#[tokio::test]
async fn openapi_matches_the_published_contract() {
    let router =
        Application::from_router(wernyx::service_info!(), endpoints().into_router()).into_router();
    let response = router
        .oneshot(
            Request::builder()
                .uri("/openapi.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_matches_contract("openapi.json", &serde_json::from_slice(&body).unwrap());
}

/// Every operation that answers without credentials, listed on purpose: a handler without
/// `CurrentUser` is public, and this test is what notices one opened by mistake. The `users`
/// operations are a public demonstration (`docs/api.md`).
#[test]
fn only_the_listed_operations_answer_without_credentials() {
    assert_eq!(
        wernyx::auth::testing::anonymous_operations(endpoints().into_router().get_openapi()),
        [
            "DELETE /users/{id}",
            "GET /users",
            "GET /users/{id}",
            "POST /users",
        ]
    );
}

#[tokio::test]
async fn mcp_tools_match_the_published_contract() {
    let user = AppUser {
        id: Uuid::nil(),
        email: "contract@example.test".into(),
        first_name: "Contract".into(),
        last_name: String::new(),
    };
    let tools = McpTestClient::authenticated(user, endpoints().into_tools())
        .list_tools()
        .await;
    assert_matches_contract("mcp-tools.json", &Value::Array(tools));
}
