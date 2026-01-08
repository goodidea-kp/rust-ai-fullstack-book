use std::sync::Arc;

use async_trait::async_trait;

use openapi::domain::account::Account as DomainAccount;
use openapi::domain::repository::account_repository::UserContext;
use openapi::domain::repository::{AccountRepository, RepoResult};
use openapi::domain::service::{AccountService, DefaultAccountService, NoopAccountService};
use openapi::models;

/// A simple in-memory fake repository to test the service layer.
struct FakeRepo {
    hit_id: String,
    list_ids: Vec<String>,
}

#[async_trait]
impl AccountRepository for FakeRepo {
    async fn get_by_id(
        &self,
        _ctx: &UserContext,
        account_id: &str,
    ) -> RepoResult<Option<DomainAccount>> {
        if account_id == self.hit_id {
            // Build a domain account with the requested id using models::Account → TryFrom
            let mut src = models::Account::new(models::AccountCategory::DepositAccount);
            src.account_id = Some(account_id.to_string());
            let acc =
                DomainAccount::try_from(src).expect("DomainAccount::try_from(models::Account)");
            Ok(Some(acc))
        } else {
            Ok(None)
        }
    }

    async fn list(
        &self,
        _ctx: &UserContext,
        _limit: Option<i64>,
        _offset: Option<i64>,
    ) -> RepoResult<Vec<DomainAccount>> {
        let mut out = Vec::new();
        for id in &self.list_ids {
            let mut src = models::Account::new(models::AccountCategory::LoanAccount);
            src.account_id = Some(id.clone());
            let acc =
                DomainAccount::try_from(src).expect("DomainAccount::try_from(models::Account)");
            out.push(acc);
        }
        Ok(out)
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn default_account_service_delegates_to_repository() {
    // Arrange: fake repository with one "hit" id and two list ids
    let hit_id = "svc-hit-1".to_string();
    let list_ids = vec!["svc-l1".to_string(), "svc-l2".to_string()];
    let repo = Arc::new(FakeRepo {
        hit_id: hit_id.clone(),
        list_ids: list_ids.clone(),
    });

    let svc = DefaultAccountService::new(repo);
    let user_id = "00000000-0000-0000-0000-000000000000";
    let ctx = UserContext {
        user_id: user_id.to_string(),
        scopes: vec![],
    };

    // Act + Assert: get_account_by_id returns Some for hit, None for miss
    let got_hit = svc
        .get_account_by_id(&ctx, &hit_id)
        .await
        .expect("svc get hit");
    assert!(got_hit.is_some());

    let got_miss = svc
        .get_account_by_id(&ctx, "missing-id")
        .await
        .expect("svc get miss");
    assert!(got_miss.is_none());

    // Act + Assert: list_accounts returns 2 items matching our setup
    let listed = svc
        .list_accounts(&ctx, None, None, None, None, Some(10), Some(0))
        .await
        .expect("svc list");
    assert_eq!(listed.len(), 2);
    let ids: std::collections::HashSet<_> = listed.into_iter().map(|a| a.id).collect();
    for id in list_ids {
        assert!(ids.contains(&id));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn noop_account_service_returns_defaults() {
    let svc = NoopAccountService;

    let ctx = UserContext {
        user_id: "00000000-0000-0000-0000-000000000000".to_string(),
        scopes: vec![],
    };
    let got = svc.get_account_by_id(&ctx, "any").await.expect("noop get");
    assert!(got.is_none());

    let listed = svc
        .list_accounts(&ctx, None, None, None, None, None, None)
        .await
        .expect("noop list");
    assert!(listed.is_empty());
}
