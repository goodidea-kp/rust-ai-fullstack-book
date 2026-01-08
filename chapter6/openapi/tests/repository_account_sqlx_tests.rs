use openapi::domain::repository::AccountRepository;
use openapi::domain::repository::account_repository::UserContext;
use openapi::infrastructure::repository::account_repository_sqlx::SqlxAccountRepository;
use openapi::infrastructure::repository::{create_pg_pool, ping_pool};
use sqlx::PgPool;
use testcontainers_modules::postgres::Postgres;
use testcontainers_modules::testcontainers::ContainerAsync;
use testcontainers_modules::testcontainers::runners::AsyncRunner;
use uuid::Uuid;
use chrono::Timelike;

#[derive(Debug, Clone)]
struct SeededAccount {
    id: Uuid,
    user_id: Uuid,
    category: &'static str,
    nickname: Option<&'static str>,
    product_name: Option<&'static str>,
    product_id: Option<&'static str>,
    description: Option<&'static str>,
    status: Option<&'static str>,
    account_open_date: Option<chrono::NaiveDate>,
    account_close_date: Option<chrono::NaiveDate>,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
}

async fn setup_db() -> (
    ContainerAsync<Postgres>,
    String,
    PgPool,
    SqlxAccountRepository,
) {
    // Start ephemeral Postgres (async)
    let container = Postgres::default().start().await.unwrap();
    let port = container.get_host_port_ipv4(5432).await.unwrap();
    let db_url = format!("postgres://postgres:postgres@127.0.0.1:{port}/postgres");

    // Create pool
    let pool = create_pg_pool(&db_url, 5).await.expect("create_pg_pool");
    // Quick connectivity check
    ping_pool(&pool).await.expect("ping_pool");

    // Create schema that mirrors migrations/V1__create_accounts.sql
    create_schema(&pool).await.expect("create_schema");

    // Repo
    let repo = SqlxAccountRepository::new(pool.clone());
    (container, db_url, pool, repo)
}

async fn create_schema(pool: &PgPool) -> Result<(), sqlx::Error> {
    // Table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS accounts (
            id UUID PRIMARY KEY,
            user_id UUID NOT NULL,
            category TEXT NOT NULL,
            nickname TEXT,
            product_name TEXT,
            product_id TEXT,
            description TEXT,
            status TEXT,
            account_open_date DATE,
            account_close_date DATE,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        );
        "#,
    )
    .execute(pool)
    .await?;

    // Indexes
    sqlx::query(
        r#"
        CREATE INDEX IF NOT EXISTS idx_accounts_category ON accounts (category)
        "#,
    )
    .execute(pool)
    .await?;
    sqlx::query(
        r#"
        CREATE INDEX IF NOT EXISTS idx_accounts_created_at ON accounts (created_at)
        "#,
    )
    .execute(pool)
    .await?;
    sqlx::query(
        r#"
        CREATE INDEX IF NOT EXISTS idx_accounts_user_id ON accounts (user_id)
        "#,
    )
    .execute(pool)
    .await?;

    Ok(())
}

async fn seed_account(pool: &PgPool, a: &SeededAccount) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO accounts (
            id, user_id, category, nickname, product_name, product_id, description, status,
            account_open_date, account_close_date, created_at, updated_at
        ) VALUES (
            $1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12
        )
        "#,
    )
    .bind(a.id)
    .bind(a.user_id)
    .bind(a.category)
    .bind(a.nickname)
    .bind(a.product_name)
    .bind(a.product_id)
    .bind(a.description)
    .bind(a.status)
    .bind(a.account_open_date)
    .bind(a.account_close_date)
    .bind(a.created_at)
    .bind(a.updated_at)
    .execute(pool)
    .await
    .map(|_| ())
}

fn truncate_to_five_fractional_digits(dt: chrono::DateTime<chrono::Utc>) -> chrono::DateTime<chrono::Utc> {
    let truncated_nanos = (dt.timestamp_subsec_nanos() / 10_000) * 10_000;
    dt.with_nanosecond(truncated_nanos).expect("valid nanoseconds")
}

#[tokio::test]
async fn repo_get_by_id_positive_returns_account_subset_fields() {
    let (_container, _db_url, pool, repo) = setup_db().await;

    let now = chrono::Utc::now();
    let acc = SeededAccount {
        id: Uuid::new_v4(),
        user_id: Uuid::nil(),
        category: "LOAN_ACCOUNT",
        nickname: Some("My Loan"),
        product_name: Some("Fixed 30"),
        product_id: Some("prod-123"),
        description: Some("Primary mortgage"),
        status: Some("OPEN"),
        account_open_date: Some(chrono::NaiveDate::from_ymd_opt(2020, 1, 15).unwrap()),
        account_close_date: None,
        created_at: now - chrono::Duration::days(1),
        updated_at: now,
    };
    seed_account(&pool, &acc).await.expect("seed account");

    let user_id = Uuid::nil().to_string();
    let ctx = UserContext {
        user_id: user_id.clone(),
        scopes: vec![],
    };
    let got = repo
        .get_by_id(&ctx, &acc.id.to_string())
        .await
        .expect("get_by_id");
    assert!(got.is_some(), "expected account to be found");
    let got = got.unwrap();

    // DomainAccount now exposes full set of fields
    assert_eq!(got.id, acc.id.to_string());
    assert_eq!(got.category.to_string(), acc.category);
    assert_eq!(got.nickname.as_deref(), acc.nickname);
    assert_eq!(got.product_name.as_deref(), acc.product_name);
    assert_eq!(got.product_id.as_deref(), acc.product_id);
    assert_eq!(got.description.as_deref(), acc.description);
    assert_eq!(got.status.as_deref(), acc.status);
    assert_eq!(got.account_open_date, acc.account_open_date);
    assert_eq!(got.account_close_date, acc.account_close_date);
    assert_eq!(
        got.created_at.map(truncate_to_five_fractional_digits),
        Some(truncate_to_five_fractional_digits(acc.created_at))
    );
    assert_eq!(
        got.updated_at.map(truncate_to_five_fractional_digits),
        Some(truncate_to_five_fractional_digits(acc.updated_at))
    );
}

#[tokio::test]
async fn repo_get_by_id_not_found_returns_none() {
    let (_container, _db_url, _pool, repo) = setup_db().await;

    let user_id = Uuid::nil().to_string();
    let ctx = UserContext {
        user_id: user_id.clone(),
        scopes: vec![],
    };
    let got = repo
        .get_by_id(&ctx, &Uuid::new_v4().to_string())
        .await
        .expect("get_by_id");
    assert!(got.is_none(), "expected None for missing id");
}

#[tokio::test]
async fn repo_get_by_id_invalid_uuid_returns_error() {
    let (_container, _db_url, _pool, repo) = setup_db().await;

    let ctx = UserContext {
        user_id: "00000000-0000-0000-0000-000000000000".to_string(),
        scopes: vec![],
    };
    let err = repo
        .get_by_id(&ctx, "not-a-uuid")
        .await
        .err()
        .expect("expected Err");
    let msg = err.to_string();
    assert!(
        msg.contains("invalid uuid"),
        "unexpected error message: {}",
        msg
    );
}

#[tokio::test]
async fn repo_list_paginates_by_created_at_desc() {
    let (_container, _db_url, pool, repo) = setup_db().await;

    // Insert three with different created_at to assert ordering desc
    let base = chrono::Utc::now();
    let mk = |days_ago: i64, name: &'static str| SeededAccount {
        id: Uuid::new_v4(),
        user_id: Uuid::nil(),
        category: "LOAN_ACCOUNT",
        nickname: Some(name),
        product_name: Some("Prod"),
        product_id: None,
        description: None,
        status: Some("OPEN"),
        account_open_date: None,
        account_close_date: None,
        created_at: base - chrono::Duration::days(days_ago),
        updated_at: base - chrono::Duration::days(days_ago),
    };

    let a1 = mk(3, "A1"); // oldest
    let a2 = mk(2, "A2");
    let a3 = mk(1, "A3"); // newest

    for a in [&a1, &a2, &a3] {
        seed_account(&pool, a).await.expect("seed");
    }

    // Page 1
    let user_id = Uuid::nil().to_string();
    let ctx = UserContext {
        user_id: user_id.clone(),
        scopes: vec![],
    };
    let first_two = repo.list(&ctx, Some(2), Some(0)).await.expect("list page1");
    assert_eq!(first_two.len(), 2);
    assert_eq!(first_two[0].nickname.as_deref(), Some("A3"));
    assert_eq!(first_two[1].nickname.as_deref(), Some("A2"));

    // Page 2
    let last = repo.list(&ctx, Some(2), Some(2)).await.expect("list page2");
    assert_eq!(last.len(), 1);
    assert_eq!(last[0].nickname.as_deref(), Some("A1"));
}

#[tokio::test]
async fn repo_list_filtered_by_ids_and_dates() {
    let (_container, _db_url, pool, repo) = setup_db().await;

    let today = chrono::Utc::now().date_naive();
    let acc_old = SeededAccount {
        id: Uuid::new_v4(),
        user_id: Uuid::nil(),
        category: "LOAN_ACCOUNT",
        nickname: Some("Old"),
        product_name: Some("Prod"),
        product_id: None,
        description: None,
        status: Some("OPEN"),
        account_open_date: Some(today - chrono::Duration::days(60)),
        account_close_date: None,
        created_at: chrono::Utc::now() - chrono::Duration::days(60),
        updated_at: chrono::Utc::now() - chrono::Duration::days(60),
    };
    let acc_new = SeededAccount {
        id: Uuid::new_v4(),
        user_id: Uuid::nil(),
        category: "LOC_ACCOUNT",
        nickname: Some("New"),
        product_name: Some("Prod"),
        product_id: None,
        description: None,
        status: Some("OPEN"),
        account_open_date: Some(today - chrono::Duration::days(5)),
        account_close_date: None,
        created_at: chrono::Utc::now() - chrono::Duration::days(5),
        updated_at: chrono::Utc::now() - chrono::Duration::days(5),
    };

    for a in [&acc_old, &acc_new] {
        seed_account(&pool, a).await.expect("seed");
    }

    // Filter by account_ids → only New
    let ids = vec![acc_new.id.to_string()];
    let user_id = Uuid::nil().to_string();
    let ctx = UserContext {
        user_id: user_id.clone(),
        scopes: vec![],
    };
    let list_ids = repo
        .list_filtered(&ctx, Some(&ids), None, None, None, Some(10), Some(0))
        .await
        .expect("list_filtered ids");
    assert_eq!(list_ids.len(), 1);
    assert_eq!(list_ids[0].id, acc_new.id.to_string());

    // Filter by date range that includes only 'old'
    let list_dates = repo
        .list_filtered(
            &ctx,
            None,
            Some(today - chrono::Duration::days(61)),
            Some(today - chrono::Duration::days(30)),
            None,
            Some(10),
            Some(0),
        )
        .await
        .expect("list_filtered dates");
    assert_eq!(list_dates.len(), 1);
    assert_eq!(list_dates[0].id, acc_old.id.to_string());

    // Negative date filter: range with no matches
    let none = repo
        .list_filtered(
            &ctx,
            None,
            Some(today - chrono::Duration::days(10)),
            Some(today - chrono::Duration::days(9)),
            None,
            Some(10),
            Some(0),
        )
        .await
        .expect("list_filtered none");
    assert!(none.is_empty());
}

#[tokio::test]
async fn repo_list_filtered_ignores_invalid_ids_returns_all() {
    let (_container, _db_url, pool, repo) = setup_db().await;

    let now = chrono::Utc::now();
    let a1 = SeededAccount {
        id: Uuid::new_v4(),
        user_id: Uuid::nil(),
        category: "LOAN_ACCOUNT",
        nickname: Some("One"),
        product_name: None,
        product_id: None,
        description: None,
        status: None,
        account_open_date: None,
        account_close_date: None,
        created_at: now,
        updated_at: now,
    };
    let a2 = SeededAccount {
        id: Uuid::new_v4(),
        user_id: Uuid::nil(),
        category: "ANNUITY_ACCOUNT",
        nickname: Some("Two"),
        product_name: None,
        product_id: None,
        description: None,
        status: None,
        account_open_date: None,
        account_close_date: None,
        created_at: now,
        updated_at: now,
    };
    for a in [&a1, &a2] {
        seed_account(&pool, a).await.expect("seed");
    }

    // Provide only invalid UUID strings → filter resolves to empty list, repo should return all
    let bad_ids = vec!["bad-uuid".into(), "another-bad".into()];
    let user_id = Uuid::nil().to_string();
    let ctx = UserContext {
        user_id: user_id.clone(),
        scopes: vec![],
    };
    let got = repo
        .list_filtered(&ctx, Some(&bad_ids), None, None, None, Some(50), Some(0))
        .await
        .expect("list_filtered");
    assert_eq!(got.len(), 2, "invalid ids should be ignored (no id filter)");
}

#[tokio::test]
async fn repo_get_by_id_wrong_user_returns_none() {
    let (_container, _db_url, pool, repo) = setup_db().await;

    let now = chrono::Utc::now();
    let acc = SeededAccount {
        id: Uuid::new_v4(),
        user_id: Uuid::nil(),
        category: "LOAN_ACCOUNT",
        nickname: Some("Loan A"),
        product_name: Some("Prod A"),
        product_id: None,
        description: None,
        status: Some("OPEN"),
        account_open_date: None,
        account_close_date: None,
        created_at: now,
        updated_at: now,
    };
    seed_account(&pool, &acc).await.expect("seed");

    // Different user_id should not see the account
    let wrong_user = Uuid::new_v4().to_string();
    let ctx = UserContext {
        user_id: wrong_user.clone(),
        scopes: vec![],
    };
    let got = repo
        .get_by_id(&ctx, &acc.id.to_string())
        .await
        .expect("get_by_id");
    assert!(got.is_none());
}
