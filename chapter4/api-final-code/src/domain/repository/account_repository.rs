use crate::domain::account::Account as DomainAccount;
use async_trait::async_trait;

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
    async fn get_by_id(&self, account_id: &str) -> super::RepoResult<Option<DomainAccount>>;

    /// List accounts with optional pagination.
    ///
    /// - limit: max rows to return; None uses implementation default.
    /// - offset: starting offset; None means start from 0.
    ///
    /// Returns an owned Vec of Accounts (empty if none).
    async fn list(
        &self,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> super::RepoResult<Vec<DomainAccount>>;

    /// List accounts with optional filters and pagination.
    ///
    /// - account_ids: filter by specific account ids (string UUIDs); provider may ignore invalid ids.
    /// - start_date/end_date: inclusive date range based on accounts.created_at (provider-specific).
    /// - limit/offset: pagination controls.
    ///
    /// Default implementation falls back to list(limit, offset) and ignores filters.
    async fn list_filtered(
        &self,
        account_ids: Option<&[String]>,
        start_date: Option<chrono::NaiveDate>,
        end_date: Option<chrono::NaiveDate>,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> super::RepoResult<Vec<DomainAccount>> {
        self.list(limit, offset).await
    }
}
