#![allow(clippy::module_name_repetitions)]
//! Adapter-level tests for HTTP wiring using the generated server.
//! Focus: headers, status codes, and minimal payload shapes.
use std::str::FromStr;
use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;
use uuid::Uuid;

use openapi::apis::account_information::{
    AccountInformation, GetAccountResponse, SearchForAccountsResponse,
};
use openapi::types::Object;
use openapi::{apis, models, server};

struct ApiImpl;

#[async_trait::async_trait]
impl apis::ErrorHandler<std::io::Error> for ApiImpl {}

#[async_trait::async_trait]
impl AccountInformation<std::io::Error> for ApiImpl {
    async fn get_account(
        &self,
        _method: &http::Method,
        _host: &axum_extra::extract::Host,
        _cookies: &axum_extra::extract::CookieJar,
        header_params: &models::GetAccountHeaderParams,
        _path_params: &models::GetAccountPathParams,
    ) -> Result<GetAccountResponse, std::io::Error> {
        // Minimal body: wrap an AnnuityAccount (types with From implemented)
        let obj = Object::from_str("AnnuityAccount").expect("object");
        let annuity = models::AnnuityAccount::new(obj);
        let body = models::AccountWithDetails::from(annuity);

        Ok(GetAccountResponse::Status200_ThisCanBeOneOfAnnuityAccount {
            body,
            x_fapi_interaction_id: Some(header_params.x_fapi_interaction_id),
        })
    }

    async fn search_for_accounts(
        &self,
        _method: &http::Method,
        _host: &axum_extra::extract::Host,
        _cookies: &axum_extra::extract::CookieJar,
        header_params: &models::SearchForAccountsHeaderParams,
        _query_params: &models::SearchForAccountsQueryParams,
    ) -> Result<SearchForAccountsResponse, std::io::Error> {
        let body = models::Accounts::new();
        Ok(SearchForAccountsResponse::Status200_ArrayOfAccounts {
            body,
            x_fapi_interaction_id: Some(header_params.x_fapi_interaction_id),
        })
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn get_account_endpoint_returns_200_and_json() {
    // Arrange
    let api_impl = Arc::new(ApiImpl);
    let app = server::new(api_impl);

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
    assert_eq!(resp.status(), StatusCode::OK);
    let headers = resp.headers();
    let header_id = headers
        .get("x-fapi-interaction-id")
        .unwrap()
        .to_str()
        .unwrap();
    assert_eq!(header_id, interaction_id.to_string());
}

#[tokio::test(flavor = "multi_thread")]
async fn search_for_accounts_endpoint_returns_200() {
    // Arrange
    let api_impl = Arc::new(ApiImpl);
    let app = server::new(api_impl);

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
    let headers = resp.headers();
    let header_id = headers
        .get("x-fapi-interaction-id")
        .unwrap()
        .to_str()
        .unwrap();
    assert_eq!(header_id, interaction_id.to_string());
}
