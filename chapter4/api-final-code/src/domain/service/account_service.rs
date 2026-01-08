use async_trait::async_trait;
use std::sync::Arc;

use crate::domain::account::Account as DomainAccount;
use crate::domain::repository::{AccountRepository, DynAccountRepository, RepoResult};

/// Use case boundary for Accounts.
#[async_trait]
pub trait AccountService: Send + Sync {
    /// Retrieve account by id.
    async fn get_account_by_id(&self, account_id: &str) -> RepoResult<Option<DomainAccount>>;

    /// List accounts with optional filters and pagination.
    async fn list_accounts(
        &self,
        account_ids: Option<&[String]>,
        start_date: Option<chrono::NaiveDate>,
        end_date: Option<chrono::NaiveDate>,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> RepoResult<Vec<DomainAccount>>;
}

/// Arc alias for dynamic AccountService
pub type DynAccountService = Arc<dyn AccountService>;

/// Default implementation delegating to a repository.
pub struct DefaultAccountService {
    repo: DynAccountRepository,
}

impl DefaultAccountService {
    pub fn new(repo: DynAccountRepository) -> Self {
        Self { repo }
    }
}

#[async_trait]
impl AccountService for DefaultAccountService {
    async fn get_account_by_id(&self, account_id: &str) -> RepoResult<Option<DomainAccount>> {
        self.repo.get_by_id(account_id).await
    }

    async fn list_accounts(
        &self,
        account_ids: Option<&[String]>,
        start_date: Option<chrono::NaiveDate>,
        end_date: Option<chrono::NaiveDate>,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> RepoResult<Vec<DomainAccount>> {
        self.repo
            .list_filtered(account_ids, start_date, end_date, limit, offset)
            .await
    }
}

/// No-op service used when storage isn't configured. Safe default for bootstrapping.
pub struct NoopAccountService;

#[async_trait]
impl AccountService for NoopAccountService {
    async fn get_account_by_id(&self, _account_id: &str) -> RepoResult<Option<DomainAccount>> {
        Ok(None)
    }

    async fn list_accounts(
        &self,
        _account_ids: Option<&[String]>,
        _start_date: Option<chrono::NaiveDate>,
        _end_date: Option<chrono::NaiveDate>,
        _limit: Option<i64>,
        _offset: Option<i64>,
    ) -> RepoResult<Vec<DomainAccount>> {
        Ok(Vec::new())
    }
}
