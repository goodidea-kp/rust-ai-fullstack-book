#![allow(clippy::module_name_repetitions)]
// Integration tests for auth + scopes wiring using testcontainers.
// These focus on adapter/middleware behavior, not full DB paths.
use std::sync::Arc;

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;
use uuid::Uuid;

use axum_extra::extract::{CookieJar, Host};
use openapi::types::Object;
use openapi::{apis, models, server};
use std::str::FromStr;
use std::sync::{Mutex, OnceLock};
// helpers module not required anymore

// Global lock to serialize env var mutations across tests
static ENV_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

struct ApiImpl;

#[async_trait::async_trait]
impl apis::ErrorHandler<std::io::Error> for ApiImpl {}

#[async_trait::async_trait]
impl openapi::apis::account_information::AccountInformation<std::io::Error> for ApiImpl {
    async fn get_account(
        &self,
        _method: &http::Method,
        _host: &Host,
        _cookies: &CookieJar,
        header_params: &models::GetAccountHeaderParams,
        _path_params: &models::GetAccountPathParams,
    ) -> Result<openapi::apis::account_information::GetAccountResponse, std::io::Error> {
        // Minimal 200 response
        let obj = Object::from_str("AnnuityAccount").expect("object");
        let annuity = models::AnnuityAccount::new(obj);
        let body = models::AccountWithDetails::from(annuity);

        Ok(openapi::apis::account_information::GetAccountResponse::Status200_ThisCanBeOneOfAnnuityAccount {
            body,
            x_fapi_interaction_id: Some(header_params.x_fapi_interaction_id),
        })
    }

    async fn search_for_accounts(
        &self,
        _method: &http::Method,
        _host: &Host,
        _cookies: &CookieJar,
        header_params: &models::SearchForAccountsHeaderParams,
        _query_params: &models::SearchForAccountsQueryParams,
    ) -> Result<openapi::apis::account_information::SearchForAccountsResponse, std::io::Error> {
        let body = models::Accounts::new();
        Ok(openapi::apis::account_information::SearchForAccountsResponse::Status200_ArrayOfAccounts {
            body,
            x_fapi_interaction_id: Some(header_params.x_fapi_interaction_id),
        })
    }
}

async fn build_app_with_require_auth(require_auth: bool, keycloak_url: &str) -> Router {
    // Configure environment for server::new
    unsafe {
        std::env::set_var("REQUIRE_AUTH", if require_auth { "true" } else { "false" });
        std::env::set_var("KEYCLOAK_URL", keycloak_url);
        // Realm isn't used when requests lack a token; keep default or set explicitly.
        std::env::set_var("KEYCLOAK_REALM", "fdx-realm");
    }

    let api_impl = Arc::new(ApiImpl);
    server::new(api_impl)
}

#[tokio::test(flavor = "multi_thread")]
async fn require_auth_missing_authorization_returns_401() {
    // Serialize mutations to process environment between tests
    let _env_guard = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();

    // Arrange: no external dependencies required for this test
    let app = build_app_with_require_auth(true, "http://localhost:8081").await;

    // Request without Authorization header → 401
    let interaction_id = Uuid::new_v4();
    let req = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .body(Body::empty())
        .unwrap();

    // Act
    let resp = app.clone().oneshot(req).await.unwrap();

    // Assert
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test(flavor = "multi_thread")]
async fn auth_disabled_allows_public_access() {
    // Serialize mutations to process environment between tests
    let _env_guard = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();

    // Arrange: auth disabled; no external Keycloak needed
    let app = build_app_with_require_auth(false, "http://localhost:8081").await;

    // With REQUIRE_AUTH=false, request proceeds (no Authorization header)
    let interaction_id = Uuid::new_v4();
    let req = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .body(Body::empty())
        .unwrap();

    // Act
    let resp = app.oneshot(req).await.unwrap();

    // Assert
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test(flavor = "multi_thread")]
async fn require_auth_missing_authorization_returns_401_for_details() {
    // Serialize mutations to process environment between tests
    let _env_guard = ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();

    // Arrange: auth required; no Authorization header sent
    let app = build_app_with_require_auth(true, "http://localhost:8081").await;

    let interaction_id = Uuid::new_v4();
    let req = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts/test-account")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .body(Body::empty())
        .unwrap();

    // Act
    let resp = app.oneshot(req).await.unwrap();

    // Assert
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}
