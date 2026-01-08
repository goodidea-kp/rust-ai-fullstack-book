use async_trait::async_trait;
use axum::extract::*;
use axum_extra::extract::{CookieJar, Host};
use bytes::Bytes;
use http::Method;
use serde::{Deserialize, Serialize};

use crate::{models, types::*};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum GetAccountResponse {
    /// This can be one of AnnuityAccount, BuyNowPayLaterAccount, CommercialAccount, DepositAccount, DigitalWallet, InsuranceAccount, InvestmentAccount, LineOfCreditAccount or LoanAccount
    Status200_ThisCanBeOneOfAnnuityAccount {
        body: models::AccountWithDetails,
        x_fapi_interaction_id: Option<uuid::Uuid>,
    },
    /// Account with id not found
    Status404_AccountWithIdNotFound {
        body: models::Error,
        x_fapi_interaction_id: Option<uuid::Uuid>,
    },
    /// Catch-all exception where request was not processed due to an internal outage/issue. Consider other more specific errors before using this error
    Status500_Catch {
        body: models::Error,
        x_fapi_interaction_id: Option<uuid::Uuid>,
    },
    /// Error when FdxVersion in Header is not one of those implemented at backend
    Status501_ErrorWhenFdxVersionInHeaderIsNotOneOfThoseImplementedAtBackend {
        body: models::Error,
        x_fapi_interaction_id: Option<uuid::Uuid>,
    },
    /// System is down for maintenance
    Status503_SystemIsDownForMaintenance {
        body: models::Error,
        x_fapi_interaction_id: Option<uuid::Uuid>,
    },
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[must_use]
#[allow(clippy::large_enum_variant)]
pub enum SearchForAccountsResponse {
    /// Array of accounts (AnnuityAccount, BuyNowPayLaterAccount, CommercialAccount, DepositAccount, DigitalWallet, InsuranceAccount, InvestmentAccount, LineOfCreditAccount or LoanAccount)
    Status200_ArrayOfAccounts {
        body: models::Accounts,
        x_fapi_interaction_id: Option<uuid::Uuid>,
    },
    /// Partial success array of accounts (AnnuityAccount, BuyNowPayLaterAccount, CommercialAccount, DepositAccount, DigitalWallet, InsuranceAccount, InvestmentAccount, LineOfCreditAccount or LoanAccount)
    Status206_PartialSuccessArrayOfAccounts {
        body: models::Accounts,
        x_fapi_interaction_id: Option<uuid::Uuid>,
    },
    /// Start or end date value is not in the ISO 8601 format
    Status400_StartOrEndDateValueIsNotInTheISO {
        body: models::Error,
        x_fapi_interaction_id: Option<uuid::Uuid>,
    },
    /// Data not found for request parameters
    Status404_DataNotFoundForRequestParameters {
        body: models::Error,
        x_fapi_interaction_id: Option<uuid::Uuid>,
    },
    /// Catch-all exception where request was not processed due to an internal outage/issue. Consider other more specific errors before using this error
    Status500_Catch {
        body: models::Error,
        x_fapi_interaction_id: Option<uuid::Uuid>,
    },
    /// Error when FdxVersion in Header is not one of those implemented at backend
    Status501_ErrorWhenFdxVersionInHeaderIsNotOneOfThoseImplementedAtBackend {
        body: models::Error,
        x_fapi_interaction_id: Option<uuid::Uuid>,
    },
    /// System is down for maintenance
    Status503_SystemIsDownForMaintenance {
        body: models::Error,
        x_fapi_interaction_id: Option<uuid::Uuid>,
    },
}

/// AccountInformation
#[async_trait]
#[allow(clippy::ptr_arg)]
pub trait AccountInformation<E: std::fmt::Debug + Send + Sync + 'static = ()>:
    super::ErrorHandler<E>
{
    /// Retrieve account details.
    ///
    /// GetAccount - GET /accounts/{accountId}
    async fn get_account(
        &self,

        method: &Method,
        host: &Host,
        cookies: &CookieJar,
        header_params: &models::GetAccountHeaderParams,
        path_params: &models::GetAccountPathParams,
    ) -> Result<GetAccountResponse, E>;

    /// Search for accounts.
    ///
    /// SearchForAccounts - GET /accounts
    async fn search_for_accounts(
        &self,

        method: &Method,
        host: &Host,
        cookies: &CookieJar,
        header_params: &models::SearchForAccountsHeaderParams,
        query_params: &models::SearchForAccountsQueryParams,
    ) -> Result<SearchForAccountsResponse, E>;
}
