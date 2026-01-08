#![allow(clippy::module_name_repetitions)]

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

async fn build_app(require_auth: bool) -> Router {
    unsafe {
        std::env::set_var("AUTH_ALLOW_INSECURE_JWT", "true");
        std::env::set_var("REQUIRE_AUTH", if require_auth { "true" } else { "false" });
        std::env::set_var("KEYCLOAK_URL", "http://localhost:8081");
        std::env::set_var("KEYCLOAK_REALM", "fdx-realm");
        // Enforce AND logic for these tests
        std::env::set_var("STRICT_SCOPE_AND_ROLE", "true");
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
async fn list_requires_basic_scope_or_role() {
    let app = build_app(true).await;

    let interaction_id = Uuid::new_v4();

    // Missing required permission → 403
    let token_forbidden = make_fake_jwt("user-a", Some("openid"), &["fdx:transactions:read"]);
    let req_forbidden = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .header("Authorization", format!("Bearer {}", token_forbidden))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req_forbidden).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // Correct scope AND role present → 200
    let token_ok = make_fake_jwt(
        "user-a",
        Some("fdx:accountbasic:read"),
        &["fdx:accountbasic:read"],
    );
    let req_ok = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .header("Authorization", format!("Bearer {}", token_ok))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req_ok).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test(flavor = "multi_thread")]
async fn details_require_detailed_scope_or_role() {
    let app = build_app(true).await;

    let interaction_id = Uuid::new_v4();

    // Missing → 403
    let token_forbidden = make_fake_jwt("user-a", Some("openid"), &["fdx:accountbasic:read"]);
    let req_forbidden = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts/abc")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .header("Authorization", format!("Bearer {}", token_forbidden))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req_forbidden).await.unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // Correct scope AND role present → 200 (accepts modern scope name)
    let token_ok = make_fake_jwt(
        "user-a",
        Some("fdx:accountdetails:read"),
        &["fdx:accountdetails:read"],
    );
    let req_ok = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts/abc")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .header("Authorization", format!("Bearer {}", token_ok))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req_ok).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}
