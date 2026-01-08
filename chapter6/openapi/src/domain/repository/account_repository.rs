use crate::domain::account::Account as DomainAccount;
use crate::models::AccountCategory;
use async_trait::async_trait;

/// Authenticated user context passed through the repository boundary.
/// Contains the user_id owner and scopes granted for the current request.
#[derive(Debug, Clone)]
pub struct UserContext {
    pub user_id: String,
    pub scopes: Vec<String>,
}

/// Loan details record retrieved from loan_accounts table.
/// Repository returns raw values; higher layers map/convert to API enums as needed.
#[derive(Debug, Clone)]
pub struct LoanDetails {
    pub annual_percentage_rate: Option<f64>,
    pub principal_balance: Option<f64>,
    pub escrow_balance: Option<f64>,
    pub original_principal: Option<f64>,
    pub originating_date: Option<chrono::NaiveDate>,
    pub loan_term: Option<i32>,
    pub total_number_of_payments: Option<i32>,
    pub next_payment_amount: Option<f64>,
    pub next_payment_date: Option<chrono::NaiveDate>,
    /// Stored as UPPERCASE text in DB (e.g., "MONTHLY"); API layer converts to enum
    pub payment_frequency: Option<String>,
    pub pay_off_amount: Option<f64>,
    pub last_payment_amount: Option<f64>,
    pub last_payment_date: Option<chrono::NaiveDate>,
    pub maturity_date: Option<chrono::NaiveDate>,
    pub interest_paid_year_to_date: Option<f64>,
    pub loan_provider_name: Option<String>,
}

/// Repository interface for account data access.
/// Methods return domain entities; mapping from DB rows occurs in infrastructure.
#[async_trait]
pub trait AccountRepository: Send + Sync {
    /// Fetch an account by its stable identifier.
    ///
    /// Ownership/borrowing:
    /// - Input: borrowed account_id (&str), no ownership transferred.
    /// - Output: owned Account moved to the caller if found.
    ///
    /// Errors:
    /// - Maps infrastructure errors into RepositoryError; prefer not to leak sqlx errors.
    async fn get_by_id(
        &self,
        ctx: &UserContext,
        account_id: &str,
    ) -> super::RepoResult<Option<DomainAccount>>;

    /// List accounts for a specific user with optional pagination.
    ///
    /// - user_id: only accounts owned by this user are returned.
    /// - limit: max rows to return; None uses implementation default.
    /// - offset: starting offset; None means start from 0.
    ///
    /// Returns an owned Vec of Accounts (empty if none).
    async fn list(
        &self,
        ctx: &UserContext,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> super::RepoResult<Vec<DomainAccount>>;

    /// Retrieve loan details for a specific account scoped to user ownership.
    async fn get_loan_details(
        &self,
        _ctx: &UserContext,
        _account_id: &str,
    ) -> super::RepoResult<Option<LoanDetails>> {
        // Default: repositories that don't support loan details can ignore.
        Ok(None)
    }

    /// List accounts for a specific user with optional filters and pagination.
    ///
    /// - user_id: only accounts owned by this user are returned.
    /// - account_ids: filter by specific account ids (string UUIDs); provider may ignore invalid ids.
    /// - start_date/end_date: inclusive date range based on accounts.created_at (provider-specific).
    /// - category: optional account category filter.
    /// - limit/offset: pagination controls.
    ///
    /// Default implementation falls back to list(user_id, limit, offset) and ignores filters.
    async fn list_filtered(
        &self,
        ctx: &UserContext,
        account_ids: Option<&[String]>,
        start_date: Option<chrono::NaiveDate>,
        end_date: Option<chrono::NaiveDate>,
        category: Option<AccountCategory>,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> super::RepoResult<Vec<DomainAccount>> {
        self.list(ctx, limit, offset).await
    }
}
