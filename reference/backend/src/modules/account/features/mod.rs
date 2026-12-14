pub mod account_summary;
pub mod delete_me;

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use serde_json::Value;
    use tower::ServiceExt;
    use uuid::Uuid;
    use wernyx::{
        application::ApplicationError,
        auth::testing,
        axum::{
            body::{Body, to_bytes},
            http::{Method, Request, StatusCode},
            response::Response,
        },
    };

    use crate::modules::{
        account::router,
        products::api::Products,
        users::api::{AppUser, Users},
    };
    use wernyx_resource::Owner;

    const USER_ID: Uuid = Uuid::from_u128(1);
    const OTHER_ID: Uuid = Uuid::from_u128(2);

    /// Fake `users` and `products` with shared state, like the real database: the user
    /// cannot be deleted while it has products (the `ON DELETE RESTRICT` FK).
    #[derive(Clone, Default)]
    struct FakeModules(Arc<Mutex<State>>);

    #[derive(Default)]
    struct State {
        users: Vec<Uuid>,
        /// Owner of each product.
        products: Vec<Uuid>,
        calls: Vec<&'static str>,
        fail_users: bool,
        fail_products: bool,
        /// Another request creates a product between the two deletion steps.
        product_created_concurrently: bool,
    }

    impl FakeModules {
        fn new() -> Self {
            let fake = Self::default();
            {
                let mut state = fake.0.lock().unwrap();
                state.users = vec![USER_ID, OTHER_ID];
                state.products = vec![USER_ID, USER_ID, OTHER_ID];
            }
            fake
        }

        fn state(&self) -> std::sync::MutexGuard<'_, State> {
            self.0.lock().unwrap()
        }
    }

    fn internal() -> ApplicationError {
        ApplicationError::Internal(wernyx::anyhow::anyhow!("Repository unavailable"))
    }

    impl Products for FakeModules {
        async fn count_owned(&self, owner: Owner) -> Result<i64, ApplicationError> {
            let mut state = self.state();
            state.calls.push("count_owned");
            if state.fail_products {
                return Err(internal());
            }
            Ok(state.products.iter().filter(|o| **o == owner.id()).count() as i64)
        }

        async fn delete_all_owned(&self, owner: Owner) -> Result<u64, ApplicationError> {
            let mut state = self.state();
            state.calls.push("delete_all_owned");
            if state.fail_products {
                return Err(internal());
            }
            let before = state.products.len();
            state
                .products
                .retain(|product_owner| *product_owner != owner.id());
            let deleted = (before - state.products.len()) as u64;
            if std::mem::take(&mut state.product_created_concurrently) {
                state.products.push(owner.id());
            }
            Ok(deleted)
        }
    }

    impl Users for FakeModules {
        async fn delete_user(&self, id: Uuid) -> Result<(), ApplicationError> {
            let mut state = self.state();
            state.calls.push("delete_user");
            if std::mem::take(&mut state.fail_users) {
                return Err(internal());
            }
            if !state.users.contains(&id) {
                return Err(ApplicationError::NotFound);
            }
            if state.products.contains(&id) {
                return Err(crate::modules::users::api::UserInUse.into());
            }
            state.users.retain(|user| *user != id);
            Ok(())
        }
    }

    async fn send(fake: &FakeModules, authenticated: bool, method: Method, uri: &str) -> Response {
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
        let (app, _) = router::endpoints(fake.clone(), fake.clone(), auth)
            .into_router()
            .split_for_parts();
        app.oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
    }

    async fn json(response: Response) -> Value {
        serde_json::from_slice(&to_bytes(response.into_body(), 4096).await.unwrap()).unwrap()
    }

    /// Every route requires a linked user, before reaching the modules.
    #[tokio::test]
    async fn every_route_requires_a_linked_user() {
        let fake = FakeModules::new();
        let mut checked = testing::assert_user_required(|auth| {
            router::endpoints(fake.clone(), fake.clone(), auth).into_router()
        })
        .await;
        checked.sort();
        assert_eq!(checked, ["DELETE /me", "GET /me/summary"]);
        assert!(fake.state().calls.is_empty());
    }

    #[tokio::test]
    async fn summary_counts_the_products_of_the_authenticated_user() {
        let fake = FakeModules::new();
        let response = send(&fake, false, Method::GET, "/me/summary").await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert!(fake.state().calls.is_empty());

        let response = send(&fake, true, Method::GET, "/me/summary").await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = json(response).await;
        assert_eq!(body["user"]["id"], USER_ID.to_string());
        assert_eq!(body["user"]["email"], "ana@example.test");
        assert_eq!(body["product_count"], 2);
    }

    #[tokio::test]
    async fn delete_me_deletes_the_products_first_and_then_the_user() {
        let fake = FakeModules::new();
        let response = send(&fake, false, Method::DELETE, "/me").await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert!(fake.state().calls.is_empty());

        let response = send(&fake, true, Method::DELETE, "/me").await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        {
            let state = fake.state();
            assert_eq!(state.calls, ["delete_all_owned", "delete_user"]);
            // Only the hydrated user's account; other data stays intact.
            assert_eq!(state.users, [OTHER_ID]);
            assert_eq!(state.products, [OTHER_ID]);
        }

        let response = send(&fake, true, Method::DELETE, "/me").await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(json(response).await["code"], "not_found");
    }

    #[tokio::test]
    async fn delete_me_can_be_repeated_after_failing_halfway() {
        let fake = FakeModules::new();
        fake.state().fail_users = true;
        let response = send(&fake, true, Method::DELETE, "/me").await;
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let body = json(response).await;
        assert_eq!(body["code"], "internal_error");
        assert!(!body.to_string().contains("Repository unavailable"));
        // Accepted intermediate state: no products, but the user still exists.
        assert!(fake.state().users.contains(&USER_ID));
        assert!(!fake.state().products.contains(&USER_ID));

        let response = send(&fake, true, Method::DELETE, "/me").await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert!(!fake.state().users.contains(&USER_ID));
    }

    #[tokio::test]
    async fn delete_me_reports_a_product_created_during_the_deletion() {
        let fake = FakeModules::new();
        fake.state().product_created_concurrently = true;
        let response = send(&fake, true, Method::DELETE, "/me").await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        assert_eq!(json(response).await["code"], "user_in_use");
        assert!(fake.state().users.contains(&USER_ID));

        let response = send(&fake, true, Method::DELETE, "/me").await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn delete_me_stops_before_the_user_if_products_fail() {
        let fake = FakeModules::new();
        fake.state().fail_products = true;
        let response = send(&fake, true, Method::DELETE, "/me").await;
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(fake.state().calls, ["delete_all_owned"]);
        assert!(fake.state().users.contains(&USER_ID));
    }

    #[test]
    fn openapi_declares_both_operations_as_protected() {
        let api = router::endpoints(FakeModules::new(), FakeModules::new(), testing::anonymous())
            .into_router()
            .into_openapi();
        let document = serde_json::to_value(api).unwrap();
        let summary = &document["paths"]["/me/summary"]["get"];
        let delete_me = &document["paths"]["/me"]["delete"];
        for (operation, statuses) in [
            (summary, &["200", "401", "403", "500", "503"][..]),
            (
                delete_me,
                &["204", "401", "403", "404", "409", "500", "503"][..],
            ),
        ] {
            assert_eq!(
                operation["security"][0]["bearerAuth"],
                serde_json::json!([])
            );
            for status in statuses {
                assert!(operation["responses"][status].is_object(), "{status}");
            }
        }
        assert!(document["components"]["schemas"]["AccountSummary"].is_object());
    }
}
