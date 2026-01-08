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
use openapi::domain::repository::account_repository::UserContext;
use openapi::domain::service::DynAccountService;
use openapi::models;
use openapi::types::Object;
use std::str::FromStr;

const SYSTEM_USER_ID: &str = "00000000-0000-0000-0000-000000000000";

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

        let ctx = UserContext {
            user_id: header_params
                .fdx_api_data_provider_id
                .clone()
                .unwrap_or_else(|| SYSTEM_USER_ID.to_string()),
            scopes: Vec::new(),
        };
        match self
            .svc
            .get_account_by_id(&ctx, &path_params.account_id)
            .await
        {
            Ok(Some(acc)) => {
                let body = self.map_domain_account(&ctx, acc).await;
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

        let ctx = UserContext {
            user_id: header_params
                .fdx_api_data_provider_id
                .clone()
                .unwrap_or_else(|| SYSTEM_USER_ID.to_string()),
            scopes: Vec::new(),
        };
        match self
            .svc
            .list_accounts(
                &ctx,
                account_ids,
                start_date,
                end_date,
                query_params.category_id,
                limit,
                offset,
            )
            .await
        {
            Ok(list) => {
                let mut accounts = Vec::with_capacity(list.len());
                for item in list {
                    let mapped = self.map_domain_account(&ctx, item).await;
                    accounts.push(mapped);
                }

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
                Ok(
                    apis::account_information::SearchForAccountsResponse::Status500_Catch {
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
}

impl ApiImpl {
    async fn map_domain_account(
        &self,
        ctx: &UserContext,
        acc: DomainAccount,
    ) -> models::AccountWithDetails {
        // Helper to build type discriminator object; Object::from_str never fails per implementation
        let obj = |s: &str| Object::from_str(s).unwrap();

        // Map optional textual status into the generated enum if possible
        let status_val = acc
            .status
            .as_deref()
            .and_then(|s| models::AccountStatus::from_str(s).ok());

        match acc.category {
            models::AccountCategory::LoanAccount => {
                let mut loan = models::LoanAccount::new(obj("LoanAccount"));
                // Base account fields
                loan.account_id = Some(acc.id.clone());
                loan.nickname = acc.nickname;
                loan.product_name = acc.product_name;
                loan.product_id = acc.product_id;
                loan.description = acc.description;
                loan.account_open_date = acc.account_open_date;
                loan.account_close_date = acc.account_close_date;
                loan.status = status_val.clone();
                loan.created_at = acc.created_at.clone();
                loan.updated_at = acc.updated_at.clone();

                // Fetch loan details from DB (no synthetic values)
                let details_opt = match self.svc.get_loan_details(ctx, &acc.id).await {
                    Ok(v) => v,
                    Err(e) => {
                        tracing::error!("failed to load loan details for {}: {}", acc.id, e);
                        None
                    }
                };

                if let Some(details) = details_opt {
                    loan.annual_percentage_rate = details.annual_percentage_rate;
                    loan.principal_balance = details.principal_balance;
                    loan.escrow_balance = details.escrow_balance;
                    loan.original_principal = details.original_principal;
                    loan.originating_date = details.originating_date;
                    loan.loan_term = details.loan_term;
                    loan.total_number_of_payments = details.total_number_of_payments;
                    loan.next_payment_amount = details.next_payment_amount;
                    loan.next_payment_date = details.next_payment_date;
                    loan.pay_off_amount = details.pay_off_amount;
                    loan.last_payment_amount = details.last_payment_amount;
                    loan.last_payment_date = details.last_payment_date;
                    loan.maturity_date = details.maturity_date;
                    loan.interest_paid_year_to_date = details.interest_paid_year_to_date;
                    loan.loan_provider_name = details.loan_provider_name;
                    // Map DB text -> enum if possible
                    loan.payment_frequency = details
                        .payment_frequency
                        .and_then(|s| models::PaymentFrequency::from_str(&s).ok());
                }

                models::AccountWithDetails::LoanAccount(loan)
            }
            models::AccountCategory::LocAccount => {
                let mut loc = models::LineOfCreditAccount::new(obj("LineOfCreditAccount"));
                loc.account_id = Some(acc.id.clone());
                loc.nickname = acc.nickname;
                loc.product_name = acc.product_name;
                loc.product_id = acc.product_id;
                loc.description = acc.description;
                loc.account_open_date = acc.account_open_date;
                loc.account_close_date = acc.account_close_date;
                loc.status = status_val.clone();

                // Do not synthesize values; return only base fields
                models::AccountWithDetails::LineOfCreditAccount(loc)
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
            // Fallback for unsupported categories: map minimal base fields to LoanAccount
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
                models::AccountWithDetails::LoanAccount(loan)
            }
        }
    }
}
