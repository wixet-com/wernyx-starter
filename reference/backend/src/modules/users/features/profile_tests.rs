//! `/me/profile` and its tools, with a fake repository: one profile per user, as the table.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;
use wernyx::{
    auth::{AuthService, testing},
    axum::{
        Router,
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    },
    mcp::testing::McpTestClient,
};
use wernyx_resource::{
    Owner,
    crud::Resource,
    singular::{Get, Update},
};

use crate::modules::users::{
    domain::model::{AppUser, Language, Profile, ProfileChanges},
    router,
};

const ANA: Uuid = Uuid::from_u128(1);
const LUIS: Uuid = Uuid::from_u128(2);
/// A user from before profiles: it has none.
const WITHOUT: Uuid = Uuid::from_u128(3);

#[derive(Clone)]
struct FakeProfiles(Arc<Mutex<HashMap<Uuid, Profile>>>);

impl FakeProfiles {
    fn new() -> Self {
        let profile = |bio: &str| Profile {
            bio: bio.into(),
            language: Language::En,
        };
        Self(Arc::new(Mutex::new(HashMap::from([
            (ANA, profile("Ana's bio")),
            (LUIS, profile("")),
        ]))))
    }
}

impl Resource for FakeProfiles {
    type Item = Profile;
}

impl Get for FakeProfiles {
    async fn get(&self, owner: Owner) -> anyhow::Result<Option<Profile>> {
        Ok(self.0.lock().unwrap().get(&owner.id()).cloned())
    }
}

impl Update for FakeProfiles {
    type Changes = ProfileChanges;

    async fn update(
        &self,
        owner: Owner,
        changes: &ProfileChanges,
    ) -> anyhow::Result<Option<Profile>> {
        Ok(self.0.lock().unwrap().get_mut(&owner.id()).map(|profile| {
            if let Some(bio) = &changes.bio {
                profile.bio = bio.clone();
            }
            if let Some(language) = changes.language {
                profile.language = language;
            }
            profile.clone()
        }))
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

fn app(profiles: &FakeProfiles, id: Uuid) -> Router {
    router::profile_endpoints(profiles.clone(), testing::authenticated(user(id)))
        .into_router()
        .split_for_parts()
        .0
}

async fn send(app: Router, method: &str, body: Option<Value>) -> (StatusCode, Value) {
    let request = Request::builder().method(method).uri("/me/profile");
    let request = match body {
        Some(body) => request
            .header("content-type", "application/json")
            .body(Body::from(body.to_string())),
        None => request.body(Body::empty()),
    }
    .unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 65536).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn each_user_reads_and_changes_only_their_profile() {
    let profiles = FakeProfiles::new();

    let (status, body) = send(app(&profiles, ANA), "GET", None).await;
    assert_eq!(
        (status, body),
        (
            StatusCode::OK,
            json!({ "bio": "Ana's bio", "language": "en" })
        )
    );
    let (status, body) = send(
        app(&profiles, ANA),
        "PATCH",
        Some(json!({ "bio": "  Backend developer ", "language": "es" })),
    )
    .await;
    assert_eq!(
        (status, body),
        (
            StatusCode::OK,
            json!({ "bio": "Backend developer", "language": "es" })
        )
    );
    // Fields left out keep their value; an empty bio clears it.
    let (_, body) = send(app(&profiles, ANA), "PATCH", Some(json!({}))).await;
    assert_eq!(
        body,
        json!({ "bio": "Backend developer", "language": "es" })
    );
    // A bio may span several lines, with its line breaks stored as line feeds.
    let (_, body) = send(
        app(&profiles, ANA),
        "PATCH",
        Some(json!({ "bio": " Backend\r\ndeveloper\r" })),
    )
    .await;
    assert_eq!(
        body,
        json!({ "bio": "Backend\ndeveloper", "language": "es" })
    );
    let (_, body) = send(app(&profiles, ANA), "PATCH", Some(json!({ "bio": "" }))).await;
    assert_eq!(body, json!({ "bio": "", "language": "es" }));

    let (status, body) = send(app(&profiles, LUIS), "GET", None).await;
    assert_eq!(
        (status, body),
        (StatusCode::OK, json!({ "bio": "", "language": "en" }))
    );
    for method in ["GET", "PATCH"] {
        let (status, body) = send(app(&profiles, WITHOUT), method, Some(json!({}))).await;
        assert_eq!(
            (status, body["code"].clone()),
            (StatusCode::NOT_FOUND, json!("not_found")),
            "{method}"
        );
    }
}

#[tokio::test]
async fn invalid_changes_are_rejected() {
    let profiles = FakeProfiles::new();
    for body in [
        json!({ "bio": "x".repeat(501) }),
        json!({ "bio": null }),
        json!({ "bio": "Tab\tseparated" }),
        json!({ "bio": "Bell\u{7}" }),
        json!({ "language": "fr" }),
        json!({ "user_id": LUIS }),
    ] {
        let (status, _) = send(app(&profiles, ANA), "PATCH", Some(body.clone())).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    }
    // `null` for the language is rejected by field, like any other value of the wrong type.
    let (status, body) = send(
        app(&profiles, ANA),
        "PATCH",
        Some(json!({ "language": null })),
    )
    .await;
    assert_eq!(
        (status, body["errors"]["language"][0]["code"].clone()),
        (StatusCode::UNPROCESSABLE_ENTITY, json!("invalid_type"))
    );
    assert_eq!(
        profiles.0.lock().unwrap()[&ANA].bio,
        "Ana's bio",
        "a rejected change changes nothing"
    );
}

#[tokio::test]
async fn the_profile_requires_a_linked_user() {
    let profiles = FakeProfiles::new();
    let checked = testing::assert_user_required(|auth: AuthService<AppUser>| {
        router::profile_endpoints(profiles.clone(), auth).into_router()
    })
    .await;
    assert_eq!(checked, ["GET /me/profile", "PATCH /me/profile"]);
}

#[tokio::test]
async fn agents_read_and_change_the_profile_of_the_token_user() {
    let profiles = FakeProfiles::new();
    let client = McpTestClient::authenticated(
        user(ANA),
        router::profile_endpoints(profiles.clone(), testing::anonymous()).into_tools(),
    );
    let tools = client.list_tools().await;
    let annotations =
        |name: &str| tools.iter().find(|tool| tool["name"] == name).unwrap()["annotations"].clone();
    assert_eq!(tools.len(), 2);
    assert_eq!(annotations("get_profile")["readOnlyHint"], true);
    assert_eq!(
        (
            annotations("update_profile")["readOnlyHint"].clone(),
            annotations("update_profile")["idempotentHint"].clone()
        ),
        (json!(false), json!(true))
    );

    let updated = client
        .call_tool("update_profile", json!({ "language": "es" }))
        .await;
    assert!(!updated.is_error, "{:?}", updated.content);
    assert_eq!(
        updated.content,
        json!({ "bio": "Ana's bio", "language": "es" })
    );
    let forged = client
        .call_tool("update_profile", json!({ "user_id": LUIS, "bio": "x" }))
        .await;
    assert!(forged.is_error);
    assert_eq!(profiles.0.lock().unwrap()[&LUIS].bio, "");
}
