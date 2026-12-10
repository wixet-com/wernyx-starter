pub mod create_user;
pub mod delete_user;
pub mod get_user;
pub mod list_users;
pub mod me;
pub mod profile;

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use serde_json::{Value, json};
    use tower::ServiceExt;
    use uuid::Uuid;
    use wx_api::axum::{
        body::{Body, to_bytes},
        http::{Method, Request, StatusCode},
        response::Response,
    };

    const USER_ID: Uuid = Uuid::from_u128(0x019535d9_3df7_79fb_b466_fa907fa17f9e);
    const USER_PATH: &str = "/users/019535d9-3df7-79fb-b466-fa907fa17f9e";
    const MISSING_USER_PATH: &str = "/users/019535d9-3df7-79fb-b466-fa907fa17f9f";
    /// User referenced by another module: the repository simulates the `ON DELETE RESTRICT` FK.
    const OWNER_ID: Uuid = Uuid::from_u128(0x019535d9_3df7_79fb_b466_fa907fa17fa0);
    const OWNER_PATH: &str = "/users/019535d9-3df7-79fb-b466-fa907fa17fa0";

    use crate::modules::users::{
        domain::{
            model::{NewUser, UserRecord},
            repository::{UserDeletion, UserListQuery, UserRepository},
        },
        router,
    };

    #[derive(Clone, Default)]
    struct FakeRepository {
        created: Arc<Mutex<Vec<(String, String)>>>,
        requested_ids: Arc<Mutex<Vec<Uuid>>>,
        delete_requests: Arc<Mutex<Vec<Uuid>>>,
        deleted_ids: Arc<Mutex<Vec<Uuid>>>,
        list_queries: Arc<Mutex<Vec<UserListQuery>>>,
        list_rows: Arc<Mutex<Option<Vec<UserRecord>>>>,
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

        async fn find_by_id(&self, id: Uuid) -> anyhow::Result<Option<UserRecord>> {
            self.requested_ids.lock().unwrap().push(id);
            anyhow::ensure!(!self.fail, "Repository unavailable");
            Ok((id == USER_ID).then(|| UserRecord {
                id: USER_ID,
                first_name: "Ana".into(),
                last_name: "García".into(),
            }))
        }

        async fn list(&self, query: &UserListQuery) -> anyhow::Result<Vec<UserRecord>> {
            self.list_queries.lock().unwrap().push(query.clone());
            anyhow::ensure!(!self.fail, "Repository unavailable");
            if let Some(rows) = &*self.list_rows.lock().unwrap() {
                return Ok(rows.clone());
            }
            Ok(vec![UserRecord {
                id: USER_ID,
                first_name: "pepe".into(),
                last_name: "lolo".into(),
            }])
        }

        async fn create(&self, user: &NewUser) -> anyhow::Result<UserRecord> {
            anyhow::ensure!(!self.fail, "Repository unavailable");
            self.created
                .lock()
                .unwrap()
                .push((user.first_name.clone(), user.last_name.clone()));
            Ok(UserRecord {
                id: USER_ID,
                first_name: user.first_name.clone(),
                last_name: user.last_name.clone(),
            })
        }
    }

    async fn send(
        repository: &FakeRepository,
        method: Method,
        uri: &str,
        body: Option<Value>,
    ) -> Response {
        let (app, _) = router::endpoints(
            repository.clone(),
            wx_api::pagination::CursorSigner::from_key([7; 32]),
            wx_api::auth::testing::anonymous(),
        )
        .into_router()
        .split_for_parts();
        let mut request = Request::builder().method(method).uri(uri);
        let body = match body {
            Some(value) => {
                request = request.header("content-type", "application/json");
                Body::from(value.to_string())
            }
            None => Body::empty(),
        };
        app.oneshot(request.body(body).unwrap()).await.unwrap()
    }

    /// Router with simulated authentication: `authenticated` decides whether there is an identity.
    async fn send_as(repository: &FakeRepository, authenticated: bool, method: Method) -> Response {
        use crate::modules::users::domain::model::AppUser;
        use wx_api::auth::testing;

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
        let (app, _) = router::endpoints(
            repository.clone(),
            wx_api::pagination::CursorSigner::from_key([7; 32]),
            auth,
        )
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
        let checked = wx_api::auth::testing::assert_user_required(|auth| {
            router::endpoints(
                repository.clone(),
                wx_api::pagination::CursorSigner::from_key([7; 32]),
                auth,
            )
            .into_router()
        })
        .await;
        // The `/users` CRUD is public, a demonstration (`docs/api.md`): only `/me` needs a user.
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

    fn mcp_client() -> wx_api::mcp::testing::McpTestClient {
        use crate::modules::users::domain::model::AppUser;

        wx_api::mcp::testing::McpTestClient::authenticated(
            AppUser {
                id: USER_ID,
                email: "ana@example.test".into(),
                first_name: "Ana".into(),
                last_name: "".into(),
            },
            router::endpoints(
                FakeRepository::default(),
                wx_api::pagination::CursorSigner::from_key([7; 32]),
                wx_api::auth::testing::anonymous(),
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
            .call_tool("whoami", json!({ "id": MISSING_USER_PATH }))
            .await;
        assert!(output.is_error);
        assert_eq!(output.content["code"], "invalid_arguments");
    }

    async fn response_json(response: Response) -> Value {
        let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn get_loads_requested_user() {
        let repository = FakeRepository::default();
        let response = send(&repository, Method::GET, USER_PATH, None).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response_json(response).await,
            json!({"id": USER_ID, "first_name": "Ana", "last_name": "García"})
        );
        assert_eq!(*repository.requested_ids.lock().unwrap(), vec![USER_ID]);
    }

    #[tokio::test]
    async fn get_returns_not_found_for_missing_user() {
        let response = send(
            &FakeRepository::default(),
            Method::GET,
            MISSING_USER_PATH,
            None,
        )
        .await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(response_json(response).await["code"], "not_found");
    }

    #[tokio::test]
    async fn delete_removes_requested_user_and_returns_no_content() {
        let repository = FakeRepository::default();
        let response = send(&repository, Method::DELETE, USER_PATH, None).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert!(
            to_bytes(response.into_body(), 1024)
                .await
                .unwrap()
                .is_empty()
        );
        assert_eq!(*repository.deleted_ids.lock().unwrap(), vec![USER_ID]);
        assert_eq!(
            send(&repository, Method::DELETE, USER_PATH, None)
                .await
                .status(),
            StatusCode::NOT_FOUND
        );
    }

    #[tokio::test]
    async fn delete_user_in_use_returns_conflict() {
        let repository = FakeRepository::default();
        let response = send(&repository, Method::DELETE, OWNER_PATH, None).await;
        assert_eq!(response.status(), StatusCode::CONFLICT);
        let body = response_json(response).await;
        assert_eq!(body["code"], "user_in_use");
        assert!(body["message"].is_string());
        assert!(body.get("errors").is_none());
        assert!(repository.deleted_ids.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn valid_uuid_ids_reach_repository() {
        let repository = FakeRepository::default();
        let ids = [Uuid::nil(), Uuid::from_u128(u128::MAX)];
        for id in ids {
            for method in [Method::GET, Method::DELETE] {
                let response = send(&repository, method, &format!("/users/{id}"), None).await;
                assert_eq!(response.status(), StatusCode::NOT_FOUND);
            }
        }
        assert_eq!(*repository.requested_ids.lock().unwrap(), ids);
        assert_eq!(*repository.delete_requests.lock().unwrap(), ids);
    }

    #[tokio::test]
    async fn invalid_ids_are_rejected_before_repository_access() {
        let repository = FakeRepository::default();
        for method in [Method::GET, Method::DELETE] {
            for id in [
                "0",
                "-1",
                "42",
                "abc",
                "019535d9-3df7-79fb-b466-fa907fa17f9z",
            ] {
                assert_eq!(
                    send(&repository, method.clone(), &format!("/users/{id}"), None)
                        .await
                        .status(),
                    StatusCode::BAD_REQUEST
                );
            }
        }
        assert!(repository.requested_ids.lock().unwrap().is_empty());
        assert!(repository.delete_requests.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn list_returns_repository_records() {
        let response = send(&FakeRepository::default(), Method::GET, "/users", None).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response_json(response).await,
            json!({"items": [{"id": USER_ID, "first_name": "pepe", "last_name": "lolo"}], "next_cursor": null, "has_more": false})
        );
    }

    #[tokio::test]
    async fn list_applies_defaults_and_normalizes_optional_filters() {
        use crate::modules::users::domain::repository::UserSort;
        use wx_api::pagination::SortDirection;
        let repository = FakeRepository::default();
        let response = send(
            &repository,
            Method::GET,
            "/users?first_name=%20Ana%20&last_name=%20%20",
            None,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let queries = repository.list_queries.lock().unwrap();
        let query = &queries[0];
        assert_eq!(query.limit, 20);
        assert_eq!(query.sort, UserSort::Id);
        assert_eq!(query.direction, SortDirection::Desc);
        assert_eq!(query.filters.first_name.as_deref(), Some("Ana"));
        assert!(query.filters.last_name.is_none());
        assert!(query.after.is_none());
    }

    #[tokio::test]
    async fn list_validates_query_before_repository_access() {
        let repository = FakeRepository::default();
        for (query, status) in [
            ("limit=0", StatusCode::UNPROCESSABLE_ENTITY),
            ("limit=101", StatusCode::UNPROCESSABLE_ENTITY),
            ("limit=abc", StatusCode::BAD_REQUEST),
            ("sort=password", StatusCode::BAD_REQUEST),
            ("sort=id%3BDROP%20TABLE%20users", StatusCode::BAD_REQUEST),
            ("password=secret", StatusCode::BAD_REQUEST),
            ("direction=sideways", StatusCode::BAD_REQUEST),
            ("unknown=value", StatusCode::BAD_REQUEST),
            ("after=", StatusCode::UNPROCESSABLE_ENTITY),
            ("after=invalid!", StatusCode::BAD_REQUEST),
        ] {
            assert_eq!(
                send(&repository, Method::GET, &format!("/users?{query}"), None)
                    .await
                    .status(),
                status,
                "{query}"
            );
        }
        for query in [
            format!("first_name={}", "a".repeat(101)),
            "first_name=An".to_owned(),
            "last_name=%20Lu%20".to_owned(),
            format!("after={}", "a".repeat(4097)),
        ] {
            assert_eq!(
                send(&repository, Method::GET, &format!("/users?{query}"), None)
                    .await
                    .status(),
                StatusCode::UNPROCESSABLE_ENTITY
            );
        }
        assert!(repository.list_queries.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn list_cursor_uses_last_returned_row_and_is_bound_to_query() {
        use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
        let repository = FakeRepository::default();
        *repository.list_rows.lock().unwrap() = Some(
            (1..=3)
                .map(|id| UserRecord {
                    id: Uuid::from_u128(id),
                    first_name: "Ana".into(),
                    last_name: format!("Surname{id}"),
                })
                .collect(),
        );
        let query = "limit=2&sort=last_name&direction=asc&first_name=%20Ana%20";
        let response = send(&repository, Method::GET, &format!("/users?{query}"), None).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = response_json(response).await;
        assert_eq!(body["items"].as_array().unwrap().len(), 2);
        assert_eq!(body["has_more"], true);
        let token = body["next_cursor"].as_str().unwrap();
        let parts: Vec<_> = token.split('.').collect();
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0], "v1");
        let payload: Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1]).unwrap()).unwrap();
        assert_eq!(payload["position"]["id"], Uuid::from_u128(2).to_string());
        assert_eq!(payload["position"]["value"], "Surname2");
        assert_eq!(payload["filters"]["first_name"], "Ana");
        // Changing the page size is allowed; changing the ordering or the filters is not.
        let response = send(
            &repository,
            Method::GET,
            &format!("/users?limit=1&sort=last_name&direction=asc&first_name=Ana&after={token}"),
            None,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let calls = repository.list_queries.lock().unwrap().len();
        for changed in [
            "sort=id&direction=asc&first_name=Ana",
            "sort=last_name&direction=desc&first_name=Ana",
            "sort=last_name&direction=asc&first_name=Luis",
            "sort=last_name&direction=asc&first_name=Ana&last_name=Xyz",
        ] {
            let response = send(
                &repository,
                Method::GET,
                &format!("/users?{changed}&after={token}"),
                None,
            )
            .await;
            assert_eq!(response.status(), StatusCode::BAD_REQUEST);
            assert_eq!(response_json(response).await["code"], "invalid_cursor");
        }
        for altered in [
            {
                let mut p = payload.clone();
                p["version"] = json!(2);
                p
            },
            {
                let mut p = payload.clone();
                p["position"]["field"] = json!("first_name");
                p
            },
            {
                let mut p = payload.clone();
                p["position"]["value"] = json!("");
                p
            },
        ] {
            // Modifying the payload without a new signature must fail before the repository.
            let token = format!(
                "{}.{}.{}",
                parts[0],
                URL_SAFE_NO_PAD.encode(serde_json::to_vec(&altered).unwrap()),
                parts[2]
            );
            assert_eq!(
                send(
                    &repository,
                    Method::GET,
                    &format!("/users?{query}&after={token}"),
                    None
                )
                .await
                .status(),
                StatusCode::BAD_REQUEST
            );
        }
        assert_eq!(repository.list_queries.lock().unwrap().len(), calls);
        // Neither the previous unsigned format nor a key from another instance is valid.
        assert_eq!(
            send(
                &repository,
                Method::GET,
                &format!("/users?{query}&after={}", parts[1]),
                None
            )
            .await
            .status(),
            StatusCode::BAD_REQUEST
        );
        let (other_app, _) = router::endpoints(
            repository.clone(),
            wx_api::pagination::CursorSigner::from_key([8; 32]),
            wx_api::auth::testing::anonymous(),
        )
        .into_router()
        .split_for_parts();
        let response = other_app
            .oneshot(
                Request::builder()
                    .uri(format!("/users?{query}&after={token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(response_json(response).await["code"], "invalid_cursor");
        assert_eq!(repository.list_queries.lock().unwrap().len(), calls);
    }

    #[tokio::test]
    async fn list_empty_and_exact_limit_pages_have_no_continuation() {
        let repository = FakeRepository::default();
        for count in [0, 2] {
            *repository.list_rows.lock().unwrap() = Some(
                (0..count)
                    .map(|id| UserRecord {
                        id: Uuid::from_u128(id),
                        first_name: "Ana".into(),
                        last_name: "García".into(),
                    })
                    .collect(),
            );
            let body =
                response_json(send(&repository, Method::GET, "/users?limit=2", None).await).await;
            assert_eq!(body["items"].as_array().unwrap().len(), count as usize);
            assert_eq!(body["has_more"], false);
            assert!(body["next_cursor"].is_null());
        }
    }

    #[tokio::test]
    async fn create_uses_normalized_request_values() {
        let repository = FakeRepository::default();
        let response = send(
            &repository,
            Method::POST,
            "/users",
            Some(json!({"first_name": " Ana ", "last_name": " García "})),
        )
        .await;
        assert_eq!(response.status(), StatusCode::CREATED);
        assert_eq!(
            *repository.created.lock().unwrap(),
            vec![("Ana".into(), "García".into())]
        );
        assert_eq!(
            response_json(response).await,
            json!({"id": USER_ID, "first_name": "Ana", "last_name": "García"})
        );
    }

    #[tokio::test]
    async fn invalid_names_are_rejected_before_persistence() {
        let repository = FakeRepository::default();
        let too_long = "á".repeat(101);
        // A blank name is a required field left empty; a long one breaks its length.
        for (first_name, last_name, field, code) in [
            ("", "García", "first_name", "required"),
            (" \t\n", "García", "first_name", "required"),
            ("Ana", "", "last_name", "required"),
            (too_long.as_str(), "García", "first_name", "length"),
            ("Ana", too_long.as_str(), "last_name", "length"),
        ] {
            let response = send(
                &repository,
                Method::POST,
                "/users",
                Some(json!({"first_name": first_name, "last_name": last_name})),
            )
            .await;
            assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
            let body = response_json(response).await;
            assert_eq!(body["code"], "validation_error");
            assert_eq!(body["errors"][field][0]["code"], code);
        }
        assert!(repository.created.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn maximum_length_is_checked_after_trim_and_counts_characters() {
        let repository = FakeRepository::default();
        let name = "á".repeat(100);
        let response = send(
            &repository,
            Method::POST,
            "/users",
            Some(json!({"first_name": format!(" {name} "), "last_name": &name})),
        )
        .await;
        assert_eq!(response.status(), StatusCode::CREATED);
        assert_eq!(
            *repository.created.lock().unwrap(),
            vec![(name.clone(), name)]
        );
    }

    #[tokio::test]
    async fn missing_or_wrongly_typed_names_are_rejected() {
        let repository = FakeRepository::default();
        for value in [
            json!({"first_name": "Ana"}),
            json!({"first_name": 1, "last_name": "García"}),
            json!({"first_name": "Ana", "last_name": null}),
        ] {
            assert_eq!(
                send(&repository, Method::POST, "/users", Some(value))
                    .await
                    .status(),
                StatusCode::UNPROCESSABLE_ENTITY
            );
        }
        assert!(repository.created.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn json_extractor_preserves_format_and_content_type_errors() {
        let repository = FakeRepository::default();
        let (app, _) = router::endpoints(
            repository.clone(),
            wx_api::pagination::CursorSigner::from_key([7; 32]),
            wx_api::auth::testing::anonymous(),
        )
        .into_router()
        .split_for_parts();
        let malformed = Request::builder()
            .method(Method::POST)
            .uri("/users")
            .header("content-type", "application/json")
            .body(Body::from("{"))
            .unwrap();
        assert_eq!(
            app.oneshot(malformed).await.unwrap().status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            send(&repository, Method::POST, "/users", None)
                .await
                .status(),
            StatusCode::UNSUPPORTED_MEDIA_TYPE
        );
        assert!(repository.created.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn repository_errors_return_internal_server_error() {
        let repository = FakeRepository {
            fail: true,
            ..Default::default()
        };
        for (method, uri, body) in [
            (Method::GET, USER_PATH, None),
            (Method::DELETE, USER_PATH, None),
            (Method::GET, "/users", None),
            (
                Method::POST,
                "/users",
                Some(json!({"first_name": "Ana", "last_name": "García"})),
            ),
        ] {
            let response = send(&repository, method, uri, body).await;
            assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
            let body = response_json(response).await;
            assert_eq!(body["code"], "internal_error");
            assert!(body.get("errors").is_none());
            assert!(!body.to_string().contains("Repository unavailable"));
        }
    }

    #[tokio::test]
    async fn use_cases_are_transport_independent_and_map_repository_and_not_found_errors() {
        use crate::modules::users::{
            application::UseCases,
            domain::repository::{UserFilters, UserSort},
        };
        use wx_api::{
            application::ApplicationError,
            pagination::{CursorSigner, PageRequest},
        };

        let repository = FakeRepository::default();
        let created = NewUser {
            first_name: "Ada".into(),
            last_name: "Lovelace".into(),
        };
        let cases = UseCases::new(repository.clone(), CursorSigner::from_key([3; 32]));
        cases.create_user(created).await.unwrap();
        assert_eq!(repository.created.lock().unwrap().len(), 1);
        assert_eq!(cases.get_user(USER_ID).await.unwrap().id, USER_ID);
        assert!(matches!(
            cases.get_user(Uuid::nil()).await,
            Err(ApplicationError::NotFound)
        ));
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

        let page = cases
            .list_users(
                PageRequest::<UserSort>::first(),
                UserFilters {
                    first_name: None,
                    last_name: None,
                },
            )
            .await
            .unwrap();
        assert_eq!(page.items.len(), 1);

        let failed = FakeRepository {
            fail: true,
            ..Default::default()
        };
        match UseCases::new(failed, CursorSigner::from_key([3; 32]))
            .get_user(USER_ID)
            .await
            .unwrap_err()
        {
            ApplicationError::Internal(error) => {
                assert!(error.to_string().contains("Repository unavailable"))
            }
            error => panic!("expected internal application error, got {error:?}"),
        }
        assert_eq!(
            cases
                .me(crate::modules::users::domain::model::AppUser {
                    id: USER_ID,
                    email: "a@example.test".into(),
                    first_name: "Ada".into(),
                    last_name: "".into(),
                })
                .id,
            USER_ID
        );
    }

    #[test]
    fn openapi_preserves_endpoints_and_response_schemas() {
        let openapi = router::endpoints(
            FakeRepository::default(),
            wx_api::pagination::CursorSigner::from_key([7; 32]),
            wx_api::auth::testing::anonymous(),
        )
        .into_router()
        .into_openapi();
        let document = serde_json::to_value(openapi).unwrap();
        assert_eq!(
            document["paths"]["/me"]["get"]["security"][0]["bearerAuth"],
            serde_json::json!([])
        );
        for status in ["401", "403", "500", "503"] {
            assert!(document["paths"]["/me"]["get"]["responses"][status].is_object());
        }

        for path in ["/users/{id}", "/users"] {
            let operation = &document["paths"][path]["get"];
            assert!(operation.is_object(), "Missing GET {path}");
            assert!(operation["responses"]["200"].is_object());
            assert!(operation["responses"]["500"].is_object());
        }

        let create = &document["paths"]["/users"]["post"];
        let delete = &document["paths"]["/users/{id}"]["delete"];
        for status in ["204", "404", "409", "500"] {
            assert!(delete["responses"][status].is_object());
        }
        for method in ["get", "delete"] {
            let operation = &document["paths"]["/users/{id}"][method];
            assert!(operation["responses"]["400"].is_object());
            let id_schema = &operation["parameters"][0]["schema"];
            assert_eq!(id_schema["type"], "string");
            assert_eq!(id_schema["format"], "uuid");
        }
        assert!(document["paths"]["/users/{id}"]["get"]["responses"]["404"].is_object());
        assert!(create["responses"]["201"].is_object());
        assert!(create["responses"]["422"].is_object());
        let list = &document["paths"]["/users"]["get"];
        for status in ["400", "422"] {
            assert!(list["responses"][status].is_object());
        }
        let parameters = list["parameters"].as_array().unwrap();
        for name in [
            "limit",
            "after",
            "sort",
            "direction",
            "first_name",
            "last_name",
        ] {
            assert!(parameters.iter().any(|parameter| parameter["name"] == name));
        }
        let response_ref =
            list["responses"]["200"]["content"]["application/json"]["schema"]["$ref"]
                .as_str()
                .unwrap();
        let page_schema =
            &document["components"]["schemas"][response_ref.rsplit('/').next().unwrap()];
        for field in ["items", "next_cursor", "has_more"] {
            assert!(page_schema["properties"][field].is_object());
        }
        assert_eq!(
            create["requestBody"]["content"]["application/json"]["schema"]["$ref"],
            "#/components/schemas/UserCreateRequest"
        );

        // The detail and the creation return the model of the listing.
        for (path, method, status) in [("/users/{id}", "get", "200"), ("/users", "post", "201")] {
            assert_eq!(
                document["paths"][path][method]["responses"][status]["content"]["application/json"]
                    ["schema"]["$ref"],
                "#/components/schemas/UserRecord"
            );
        }
        for schema in [
            "UserRecord",
            "UserCreateRequest",
            "ApiErrorResponse",
            "ValidationIssue",
        ] {
            assert!(document["components"]["schemas"][schema].is_object());
        }
        assert_eq!(
            document["components"]["schemas"]["UserRecord"]["properties"]["id"]["format"],
            "uuid"
        );
        for field in ["first_name", "last_name"] {
            let schema =
                &document["components"]["schemas"]["UserCreateRequest"]["properties"][field];
            assert_eq!(schema["minLength"], 1);
            assert_eq!(schema["maxLength"], 100);
        }
    }
}
