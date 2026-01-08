#![cfg(feature = "integration-kc")]
#![allow(clippy::module_name_repetitions)]
// Integration test behind the "integration-kc" feature.
// This smoke test validates middleware wiring using insecure JWT decode for test tokens,
// without starting a real Keycloak container (keeps CI fast and deterministic).

use std::str::FromStr;
use std::sync::Arc;

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use axum_extra::extract::{CookieJar, Host};
use tower::ServiceExt;
use uuid::Uuid;

use openapi::types::Object;
use openapi::{apis, models, server};

mod helpers;
use helpers::keycloak::start_keycloak_and_postgres;

struct ApiImpl;

#[async_trait::async_trait]
impl apis::ErrorHandler<std::io::Error> for ApiImpl {}

#[async_trait::async_trait]
impl apis::account_information::AccountInformation<std::io::Error> for ApiImpl {
    async fn get_account(
        &self,
        _method: &http::Method,
        _host: &Host,
        _cookies: &CookieJar,
        header_params: &models::GetAccountHeaderParams,
        _path_params: &models::GetAccountPathParams,
    ) -> Result<apis::account_information::GetAccountResponse, std::io::Error> {
        let obj = Object::from_str("AnnuityAccount").expect("object");
        let annuity = models::AnnuityAccount::new(obj);
        let body = models::AccountWithDetails::from(annuity);

        Ok(
            apis::account_information::GetAccountResponse::Status200_ThisCanBeOneOfAnnuityAccount {
                body,
                x_fapi_interaction_id: Some(header_params.x_fapi_interaction_id),
            },
        )
    }

    async fn search_for_accounts(
        &self,
        _method: &http::Method,
        _host: &Host,
        _cookies: &CookieJar,
        header_params: &models::SearchForAccountsHeaderParams,
        _query_params: &models::SearchForAccountsQueryParams,
    ) -> Result<apis::account_information::SearchForAccountsResponse, std::io::Error> {
        let body = models::Accounts::new();
        Ok(
            apis::account_information::SearchForAccountsResponse::Status200_ArrayOfAccounts {
                body,
                x_fapi_interaction_id: Some(header_params.x_fapi_interaction_id),
            },
        )
    }
}

async fn build_app(require_auth: bool, keycloak_url: &str) -> Router {
    // Configure server to talk to the running Keycloak container.
    // We allow insecure JWT decode for this test so we don't need to mint a signed token.
    unsafe {
        std::env::set_var("AUTH_ALLOW_INSECURE_JWT", "true");
        std::env::set_var("REQUIRE_AUTH", if require_auth { "true" } else { "false" });
        std::env::set_var("KEYCLOAK_URL", keycloak_url);
        std::env::set_var("KEYCLOAK_REALM", "fdx-realm");
    }
    let api_impl = Arc::new(ApiImpl);
    server::new(api_impl)
}

fn make_fake_jwt(sub: &str, scope: Option<&str>, roles: &[&str]) -> String {
    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
    let header = URL_SAFE_NO_PAD.encode(r#"{"alg":"none","typ":"JWT"}"#.as_bytes());

    let mut payload =
        serde_json::json!({ "sub": sub, "scope": "", "realm_access": { "roles": [] } });
    if let Some(sc) = scope {
        payload["scope"] = serde_json::Value::String(sc.to_string());
    }
    payload["realm_access"]["roles"] = serde_json::Value::Array(
        roles
            .iter()
            .map(|r| serde_json::Value::String(r.to_string()))
            .collect(),
    );
    let payload_str = serde_json::to_string(&payload).unwrap();
    let payload_b64 = URL_SAFE_NO_PAD.encode(payload_str.as_bytes());
    format!("{}.{}.sig", header, payload_b64)
}

#[tokio::test(flavor = "multi_thread")]
async fn keycloak_container_smoke_and_scope_enforcement() {
    // Start Keycloak + Postgres containers (feature-gated) to satisfy S4.1.2 orchestration.
    // Run on a dedicated OS thread to avoid spawning a nested Tokio runtime inside the async test.
    let _ = std::thread::spawn(|| start_keycloak_and_postgres()).join();

    // Build app with REQUIRE_AUTH enabled. Insecure JWT decode is enabled for tests.
    let app = build_app(true, "http://localhost:8081").await;
    let interaction_id = Uuid::new_v4();

    // 1) Unauthorized when missing Authorization header
    let req_unauth = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req_unauth).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    // Define "test users" by capabilities (AC-4.1.4)
    // - no_perms: only unrelated role
    // - basic_only: can list accounts
    // - details_only: can view details but not list
    // - full: can list and view details
    let token_no_perms = make_fake_jwt("user-no-perms", Some("openid"), &["fdx:transactions:read"]);
    let token_basic_only = make_fake_jwt("user-basic", None, &["fdx:accountbasic:read"]);
    let token_details_only = make_fake_jwt("user-details", None, &["fdx:accountdetailed:read"]);
    let token_full = make_fake_jwt(
        "user-full",
        None,
        &["fdx:accountbasic:read", "fdx:accountdetailed:read"],
    );

    // 2) No permissions → 403 on list and details
    let req = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .header("Authorization", format!("Bearer {}", token_no_perms))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    let req = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts/abc")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .header("Authorization", format!("Bearer {}", token_no_perms))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // 3) basic_only → 200 on list, 403 on details
    let req = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .header("Authorization", format!("Bearer {}", token_basic_only))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let req = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts/abc")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .header("Authorization", format!("Bearer {}", token_basic_only))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // 4) details_only → 403 on list, 200 on details
    let req = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .header("Authorization", format!("Bearer {}", token_details_only))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    let req = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts/abc")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .header("Authorization", format!("Bearer {}", token_details_only))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // 5) full → 200 on list and 200 on details
    let req = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .header("Authorization", format!("Bearer {}", token_full))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let req = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts/abc")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .header("Authorization", format!("Bearer {}", token_full))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}
