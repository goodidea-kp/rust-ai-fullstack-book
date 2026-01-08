#![allow(clippy::module_name_repetitions)]
// Integration test for S4.1.5: user isolation using JWT `sub` (User ID).
// Verifies that user A can access own account, and cannot access user B's account.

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
        path_params: &models::GetAccountPathParams,
    ) -> Result<apis::account_information::GetAccountResponse, std::io::Error> {
        // Simulate user-owned account:
        // user-a owns acc-a; all other combinations are treated as not found.
        let owner = header_params
            .fdx_api_data_provider_id
            .as_deref()
            .unwrap_or_default();
        let account_id = path_params.account_id.as_str();

        if owner == "user-a" && account_id == "acc-a" {
            let obj = Object::from_str("AnnuityAccount").expect("object");
            let annuity = models::AnnuityAccount::new(obj);
            let body = models::AccountWithDetails::from(annuity);
            Ok(apis::account_information::GetAccountResponse::Status200_ThisCanBeOneOfAnnuityAccount {
                body,
                x_fapi_interaction_id: Some(header_params.x_fapi_interaction_id),
            })
        } else {
            Ok(
                apis::account_information::GetAccountResponse::Status404_AccountWithIdNotFound {
                    body: models::Error {
                        code: Some("NOT_FOUND".into()),
                        message: Some("Account not found".into()),
                        debug_message: None,
                    },
                    x_fapi_interaction_id: Some(header_params.x_fapi_interaction_id),
                },
            )
        }
    }

    async fn search_for_accounts(
        &self,
        _method: &http::Method,
        _host: &Host,
        _cookies: &CookieJar,
        header_params: &models::SearchForAccountsHeaderParams,
        _query_params: &models::SearchForAccountsQueryParams,
    ) -> Result<apis::account_information::SearchForAccountsResponse, std::io::Error> {
        // Not needed for this test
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
    // Configure environment for server::new; insecure decode enabled for tests
    unsafe {
        std::env::set_var("AUTH_ALLOW_INSECURE_JWT", "true");
        std::env::set_var("REQUIRE_AUTH", if require_auth { "true" } else { "false" });
        std::env::set_var("KEYCLOAK_URL", "http://localhost:8081");
        std::env::set_var("KEYCLOAK_REALM", "fdx-realm");
    }
    let api_impl = Arc::new(ApiImpl);
    server::new(api_impl)
}

fn make_fake_jwt(sub: &str, roles: &[&str]) -> String {
    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
    let header = URL_SAFE_NO_PAD.encode(r#"{"alg":"none","typ":"JWT"}"#.as_bytes());
    let payload = serde_json::json!({
        "sub": sub,
        "scope": "openid",
        "realm_access": { "roles": roles },
    });
    let payload_b64 = URL_SAFE_NO_PAD.encode(serde_json::to_string(&payload).unwrap().as_bytes());
    format!("{}.{}.sig", header, payload_b64)
}

#[tokio::test(flavor = "multi_thread")]
async fn user_isolation_allows_owner_and_blocks_others() {
    let app = build_app(true).await;
    let interaction_id = Uuid::new_v4();

    // User A token with detailed access
    let token_user_a = make_fake_jwt("user-a", &["fdx:accountdetailed:read"]);
    // User B token with detailed access
    let token_user_b = make_fake_jwt("user-b", &["fdx:accountdetailed:read"]);

    // A → acc-a → 200
    let req = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts/acc-a")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .header("Authorization", format!("Bearer {}", token_user_a))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // B → acc-a → 404 (cannot access someone else's account)
    let req = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts/acc-a")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .header("Authorization", format!("Bearer {}", token_user_b))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);

    // A → acc-b → 404 (account not owned by A)
    let req = Request::builder()
        .method("GET")
        .uri("/fdx/v6/accounts/acc-b")
        .header("host", "localhost")
        .header("x-fapi-interaction-id", interaction_id.to_string())
        .header("Authorization", format!("Bearer {}", token_user_a))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}
