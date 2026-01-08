use async_trait::async_trait;
use std::sync::Arc;

use crate::domain::account::Account as DomainAccount;
use crate::domain::repository::account_repository::{LoanDetails, UserContext};
use crate::domain::repository::{AccountRepository, DynAccountRepository, RepoResult};

/// Use case boundary for Accounts.
#[async_trait]
pub trait AccountService: Send + Sync {
    /// Retrieve account by id for a specific user.
    async fn get_account_by_id(
        &self,
        ctx: &UserContext,
        account_id: &str,
    ) -> RepoResult<Option<DomainAccount>>;

    /// Retrieve loan details for an account (if applicable).
    async fn get_loan_details(
        &self,
        ctx: &UserContext,
        account_id: &str,
    ) -> RepoResult<Option<LoanDetails>>;

    /// List accounts for a specific user with optional filters and pagination.
    async fn list_accounts(
        &self,
        ctx: &UserContext,
        account_ids: Option<&[String]>,
        start_date: Option<chrono::NaiveDate>,
        end_date: Option<chrono::NaiveDate>,
        category: Option<crate::models::AccountCategory>,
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
    async fn get_account_by_id(
        &self,
        ctx: &UserContext,
        account_id: &str,
    ) -> RepoResult<Option<DomainAccount>> {
        self.repo.get_by_id(ctx, account_id).await
    }

    async fn get_loan_details(
        &self,
        ctx: &UserContext,
        account_id: &str,
    ) -> RepoResult<Option<LoanDetails>> {
        self.repo.get_loan_details(ctx, account_id).await
    }

    async fn list_accounts(
        &self,
        ctx: &UserContext,
        account_ids: Option<&[String]>,
        start_date: Option<chrono::NaiveDate>,
        end_date: Option<chrono::NaiveDate>,
        category: Option<crate::models::AccountCategory>,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> RepoResult<Vec<DomainAccount>> {
        self.repo
            .list_filtered(
                ctx,
                account_ids,
                start_date,
                end_date,
                category,
                limit,
                offset,
            )
            .await
    }
}

/// No-op service used when storage isn't configured. Safe default for bootstrapping.
pub struct NoopAccountService;

#[async_trait]
impl AccountService for NoopAccountService {
    async fn get_account_by_id(
        &self,
        _ctx: &UserContext,
        _account_id: &str,
    ) -> RepoResult<Option<DomainAccount>> {
        Ok(None)
    }

    async fn get_loan_details(
        &self,
        _ctx: &UserContext,
        _account_id: &str,
    ) -> RepoResult<Option<LoanDetails>> {
        Ok(None)
    }

    async fn list_accounts(
        &self,
        _ctx: &UserContext,
        _account_ids: Option<&[String]>,
        _start_date: Option<chrono::NaiveDate>,
        _end_date: Option<chrono::NaiveDate>,
        _category: Option<crate::models::AccountCategory>,
        _limit: Option<i64>,
        _offset: Option<i64>,
    ) -> RepoResult<Vec<DomainAccount>> {
        Ok(Vec::new())
    }
}
