#![allow(clippy::module_name_repetitions)]
//! HTTP adapter (ApiImpl)
//!
//! Purpose: isolates HTTP concerns from domain/service (cognitive load: clear I/O boundary).
//! Maps DomainAccount → OpenAPI models and delegates to DynAccountService.
//! Keep thin; no business logic or DB here.
use axum_extra::extract::{CookieJar, Host};
use http::Method;
use openapi::apis;
use openapi::domain::account::Account as DomainAccount;
use openapi::domain::service::DynAccountService;
use openapi::models;
use openapi::types::Object;
use std::str::FromStr;

pub struct ApiImpl {
    pub svc: DynAccountService,
}

impl ApiImpl {
    pub fn new(svc: DynAccountService) -> Self {
        Self { svc }
    }
}

impl apis::ErrorHandler<std::io::Error> for ApiImpl {}

#[async_trait::async_trait]
impl apis::account_information::AccountInformation<std::io::Error> for ApiImpl {
    #[tracing::instrument(
        name = "api.get_account",
        skip(self, _method, _host, _cookies, header_params),
        fields(account_id = %path_params.account_id)
    )]
    async fn get_account(
        &self,
        _method: &Method,
        _host: &Host,
        _cookies: &CookieJar,
        header_params: &models::GetAccountHeaderParams,
        path_params: &models::GetAccountPathParams,
    ) -> Result<apis::account_information::GetAccountResponse, std::io::Error> {
        tracing::info!(
            "get_account called for account_id: {}",
            path_params.account_id
        );

        match self.svc.get_account_by_id(&path_params.account_id).await {
            Ok(Some(acc)) => {
                let body = map_domain_account(acc);
                Ok(apis::account_information::GetAccountResponse::Status200_ThisCanBeOneOfAnnuityAccount {
                    body,
                    x_fapi_interaction_id: Some(header_params.x_fapi_interaction_id),
                })
            }
            Ok(None) => Ok(
                apis::account_information::GetAccountResponse::Status404_AccountWithIdNotFound {
                    body: models::Error {
                        code: Some("404".to_string()),
                        message: Some("Account not found".to_string()),
                        debug_message: None,
                    },
                    x_fapi_interaction_id: Some(header_params.x_fapi_interaction_id),
                },
            ),
            Err(err) => {
                tracing::error!("get_account service error: {}", err);
                Ok(
                    apis::account_information::GetAccountResponse::Status500_Catch {
                        body: models::Error {
                            code: Some("500".to_string()),
                            message: Some("Internal server error".to_string()),
                            debug_message: Some(err.to_string()),
                        },
                        x_fapi_interaction_id: Some(header_params.x_fapi_interaction_id),
                    },
                )
            }
        }
    }

    #[tracing::instrument(
        name = "api.search_for_accounts",
        skip(self, _method, _host, _cookies, header_params, query_params)
    )]
    async fn search_for_accounts(
        &self,
        _method: &Method,
        _host: &Host,
        _cookies: &CookieJar,
        header_params: &models::SearchForAccountsHeaderParams,
        query_params: &models::SearchForAccountsQueryParams,
    ) -> Result<apis::account_information::SearchForAccountsResponse, std::io::Error> {
        tracing::info!("search_for_accounts called");

        // Honor limit from query params if provided and parse optional offset (string) into non-negative i64
        let limit = query_params.limit.map(|v| v as i64).or(Some(10));
        let offset = query_params
            .offset
            .as_ref()
            .and_then(|s| s.parse::<i64>().ok())
            .map(|v| v.max(0))
            .or(Some(0));

        // Build optional filters from query params
        let account_ids = if query_params.account_ids.is_empty() {
            None
        } else {
            Some(query_params.account_ids.as_slice())
        };
        let start_date = query_params.start_date;
        let end_date = query_params.end_date;

        match self
            .svc
            .list_accounts(account_ids, start_date, end_date, limit, offset)
            .await
        {
            Ok(list) => {
                let accounts = list.into_iter().map(map_domain_account).collect::<Vec<_>>();

                // Basic page metadata using numeric offset pagination
                let l = limit.unwrap_or(10);
                let o = offset.unwrap_or(0);
                let has_next = (accounts.len() as i64) == l;

                let mut page = models::PageMetadata::new();
                page.next_offset = if has_next {
                    Some((o + l).to_string())
                } else {
                    None
                };
                page.prev_offset = if o > 0 {
                    Some(o.saturating_sub(l).to_string())
                } else {
                    None
                };

                Ok(apis::account_information::SearchForAccountsResponse::Status200_ArrayOfAccounts {
                    body: models::Accounts {
                        page: Some(page),
                        links: None,
                        accounts: Some(accounts),
                    },
                    x_fapi_interaction_id: Some(header_params.x_fapi_interaction_id),
                })
            }
            Err(err) => {
                tracing::error!("search_for_accounts service error: {}", err);
                Ok(apis::account_information::SearchForAccountsResponse::Status500_Catch {
                    body: models::Error {
                        code: Some("500".to_string()),
                        message: Some("Internal server error".to_string()),
                        debug_message: Some(err.to_string()),
                    },
                    x_fapi_interaction_id: Some(header_params.x_fapi_interaction_id),
                })
            }
        }
    }
}

fn map_domain_account(acc: DomainAccount) -> models::AccountWithDetails {
    // Helper to build type discriminator object; Object::from_str never fails per implementation
    // Enriched mapping: propagate acc.id, acc.nickname, and acc.product_name into supported variants.
    let obj = |s: &str| Object::from_str(s).unwrap();
    // Map optional textual status into the generated enum if possible
    let status_val = acc
        .status
        .as_deref()
        .and_then(|s| models::AccountStatus::from_str(s).ok());

    match acc.category {
        models::AccountCategory::LoanAccount => {
            let mut loan = models::LoanAccount::new(obj("LoanAccount"));
            loan.account_id = Some(acc.id);
            loan.nickname = acc.nickname;
            loan.product_name = acc.product_name;
            loan.product_id = acc.product_id;
            loan.description = acc.description;
            loan.account_open_date = acc.account_open_date;
            loan.account_close_date = acc.account_close_date;
            loan.status = status_val.clone();
            models::AccountWithDetails::from(loan)
        }
        models::AccountCategory::LocAccount => {
            let mut loc = models::LineOfCreditAccount::new(obj("LineOfCreditAccount"));
            loc.account_id = Some(acc.id);
            loc.nickname = acc.nickname;
            loc.product_name = acc.product_name;
            loc.product_id = acc.product_id;
            loc.description = acc.description;
            loc.account_open_date = acc.account_open_date;
            loc.account_close_date = acc.account_close_date;
            loc.status = status_val.clone();
            models::AccountWithDetails::from(loc)
        }
        models::AccountCategory::AnnuityAccount => {
            let mut ann = models::AnnuityAccount::new(obj("AnnuityAccount"));
            ann.account_id = Some(acc.id);
            ann.nickname = acc.nickname;
            ann.product_name = acc.product_name;
            ann.product_id = acc.product_id;
            ann.description = acc.description;
            ann.account_open_date = acc.account_open_date;
            ann.account_close_date = acc.account_close_date;
            ann.status = status_val.clone();
            models::AccountWithDetails::from(ann)
        }
        // Fallback for unsupported categories: map to LoanAccount
        _ => {
            let mut loan = models::LoanAccount::new(obj("LoanAccount"));
            loan.account_id = Some(acc.id);
            loan.nickname = acc.nickname;
            loan.product_name = acc.product_name;
            loan.product_id = acc.product_id;
            loan.description = acc.description;
            loan.account_open_date = acc.account_open_date;
            loan.account_close_date = acc.account_close_date;
            loan.status = status_val.clone();
            models::AccountWithDetails::from(loan)
        }
    }
}
