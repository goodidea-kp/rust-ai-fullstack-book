use testcontainers::runners::AsyncRunner;
use testcontainers_modules::postgres::Postgres;

use openapi::domain::repository::account_repository::UserContext;
use openapi::infrastructure::{create_pg_pool, make_account_repository, run_migrations};
use openapi::models::AccountCategory;

#[test]
fn account_repository_get_by_id_and_list_work_with_postgres() {
    // Start ephemeral Postgres in async block below

    // Drive async code without requiring tokio macros feature
    let rt = tokio::runtime::Runtime::new().expect("create tokio runtime");

    rt.block_on(async {
        // Start ephemeral Postgres using testcontainers (async)
        let pg = Postgres::default()
            .start()
            .await
            .expect("start postgres testcontainer");
        let port = pg.get_host_port_ipv4(5432).await.unwrap();
        let db_url = format!("postgres://postgres:postgres@127.0.0.1:{}/postgres", port);

        // Run migrations to create schema
        run_migrations(&db_url).await.expect("migrations run");

        // Create pool
        let pool = create_pg_pool(&db_url, 5).await.expect("create pool");

        // Seed two accounts
        let id1 = uuid::Uuid::new_v4();
        let id2 = uuid::Uuid::new_v4();
        // Use a fixed user for both to satisfy user_id filtering
        let test_user = uuid::Uuid::nil();

        sqlx::query(
            r#"
            INSERT INTO accounts (id, user_id, category, nickname, product_name)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(id1)
        .bind(test_user)
        .bind("DEPOSIT_ACCOUNT")
        .bind(Some("First Account"))
        .bind(Some("Checking"))
        .execute(&pool)
        .await
        .expect("insert account 1");

        sqlx::query(
            r#"
            INSERT INTO accounts (id, user_id, category, nickname, product_name)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(id2)
        .bind(test_user)
        .bind("LOAN_ACCOUNT")
        .bind(Some("Second Account"))
        .bind(Some("Mortgage"))
        .execute(&pool)
        .await
        .expect("insert account 2");

        // Create repository
        let repo = make_account_repository(pool.clone());
        let user_id = test_user.to_string();
        let ctx = UserContext {
            user_id: user_id.clone(),
            scopes: vec![],
        };

        // get_by_id
        let fetched = repo
            .get_by_id(&ctx, &id1.to_string())
            .await
            .expect("get_by_id result");
        assert!(fetched.is_some(), "expected account to be found");
        let acc = fetched.unwrap();
        assert_eq!(acc.id, id1.to_string());
        assert!(matches!(acc.category, AccountCategory::DepositAccount));
        assert_eq!(acc.nickname.as_deref(), Some("First Account"));
        assert_eq!(acc.product_name.as_deref(), Some("Checking"));

        // list
        let list = repo
            .list(&ctx, Some(10), Some(0))
            .await
            .expect("list result");
        assert!(
            list.len() >= 2,
            "expected at least 2 accounts, got {}",
            list.len()
        );

        // Ensure our seeded IDs are present in the list
        let ids: std::collections::HashSet<_> = list.into_iter().map(|a| a.id).collect();
        assert!(ids.contains(&id1.to_string()));
        assert!(ids.contains(&id2.to_string()));
    });
}
