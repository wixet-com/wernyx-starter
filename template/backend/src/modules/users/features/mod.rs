pub mod me;

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use serde_json::{Value, json};
    use tower::ServiceExt;
    use uuid::Uuid;
    use wernyx::axum::{
        body::{Body, to_bytes},
        http::{Method, Request, StatusCode},
        response::Response,
    };

    const USER_ID: Uuid = Uuid::from_u128(0x019535d9_3df7_79fb_b466_fa907fa17f9e);
    /// User referenced by another module: the repository simulates the `ON DELETE RESTRICT` FK.
    const OWNER_ID: Uuid = Uuid::from_u128(0x019535d9_3df7_79fb_b466_fa907fa17fa0);

    use crate::modules::users::{
        domain::repository::{UserDeletion, UserRepository},
        router,
    };

    #[derive(Clone, Default)]
    struct FakeRepository {
        delete_requests: Arc<Mutex<Vec<Uuid>>>,
        deleted_ids: Arc<Mutex<Vec<Uuid>>>,
        fail: bool,
    }

    impl UserRepository for FakeRepository {
        async fn delete(&self, id: Uuid) -> anyhow::Result<UserDeletion> {
            self.delete_requests.lock().unwrap().push(id);
            anyhow::ensure!(!self.fail, "Repository unavailable");
            if id == OWNER_ID {
                return Ok(UserDeletion::InUse);
            }
            let mut deleted = self.deleted_ids.lock().unwrap();
            if id != USER_ID || deleted.contains(&id) {
                return Ok(UserDeletion::NotFound);
            }
            deleted.push(id);
            Ok(UserDeletion::Deleted)
        }
    }

    /// Router with simulated authentication: `authenticated` decides whether there is an identity.
    async fn send_as(repository: &FakeRepository, authenticated: bool, method: Method) -> Response {
        use crate::modules::users::domain::model::AppUser;
        use wernyx::auth::testing;

        let auth = if authenticated {
            testing::authenticated(AppUser {
                id: USER_ID,
                email: "ana@example.test".into(),
                first_name: "Ana".into(),
                last_name: "".into(),
            })
        } else {
            testing::anonymous()
        };
        let (app, _) = router::endpoints(repository.clone(), auth)
            .into_router()
            .split_for_parts();
        app.oneshot(
            Request::builder()
                .method(method)
                .uri("/me")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
    }

    /// Every route that requires a user answers `401` anonymous and `403` unlinked.
    #[tokio::test]
    async fn every_protected_route_requires_a_linked_user() {
        let repository = FakeRepository::default();
        let checked = wernyx::auth::testing::assert_user_required(|auth| {
            router::endpoints(repository.clone(), auth).into_router()
        })
        .await;
        // A route that changes either way has to change this list.
        assert_eq!(checked, ["GET /me"]);
    }

    #[tokio::test]
    async fn me_returns_the_authenticated_user() {
        let repository = FakeRepository::default();
        let response = send_as(&repository, false, Method::GET).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let response = send_as(&repository, true, Method::GET).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        assert_eq!(body["id"], USER_ID.to_string());
        assert_eq!(body["email"], "ana@example.test");
        // Account deletion belongs to the `account` process, not this module.
        let response = send_as(&repository, true, Method::DELETE).await;
        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
        assert!(repository.delete_requests.lock().unwrap().is_empty());
    }

    fn mcp_client() -> wernyx::mcp::testing::McpTestClient {
        use crate::modules::users::domain::model::AppUser;

        wernyx::mcp::testing::McpTestClient::authenticated(
            AppUser {
                id: USER_ID,
                email: "ana@example.test".into(),
                first_name: "Ana".into(),
                last_name: "".into(),
            },
            router::endpoints(
                FakeRepository::default(),
                wernyx::auth::testing::anonymous(),
            )
            .into_tools(),
        )
    }

    #[tokio::test]
    async fn mcp_whoami_returns_the_user_of_the_token() {
        let client = mcp_client();
        let tools = client.list_tools().await;
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0]["name"], "whoami");
        assert_eq!(tools[0]["annotations"]["readOnlyHint"], true);
        assert_eq!(
            tools[0]["outputSchema"]["required"],
            json!(["id", "email", "first_name", "last_name"])
        );

        let output = client.call_tool("whoami", json!({})).await;
        assert!(!output.is_error);
        assert_eq!(
            output.content,
            json!({
                "id": USER_ID,
                "email": "ana@example.test",
                "first_name": "Ana",
                "last_name": "",
            })
        );
    }

    #[tokio::test]
    async fn mcp_whoami_cannot_ask_for_another_user() {
        let output = mcp_client()
            .call_tool("whoami", json!({ "id": OWNER_ID }))
            .await;
        assert!(output.is_error);
        assert_eq!(output.content["code"], "invalid_arguments");
    }

    async fn response_json(response: Response) -> Value {
        let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn use_cases_map_repository_outcomes_to_application_errors() {
        use crate::modules::users::application::UseCases;
        use wernyx::application::ApplicationError;

        let cases = UseCases::new(FakeRepository::default());
        cases.delete_user(USER_ID).await.unwrap();
        assert!(matches!(
            cases.delete_user(USER_ID).await,
            Err(ApplicationError::NotFound)
        ));
        assert!(matches!(
            cases.delete_user(OWNER_ID).await,
            Err(ApplicationError::Conflict {
                code: "user_in_use",
                ..
            })
        ));

        let failed = FakeRepository {
            fail: true,
            ..Default::default()
        };
        match UseCases::new(failed)
            .delete_user(USER_ID)
            .await
            .unwrap_err()
        {
            ApplicationError::Internal(error) => {
                assert!(error.to_string().contains("Repository unavailable"))
            }
            error => panic!("expected internal application error, got {error:?}"),
        }
    }
}
