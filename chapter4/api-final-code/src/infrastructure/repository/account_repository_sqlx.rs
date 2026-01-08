#![allow(clippy::module_name_repetitions)]
//! Postgres/SQLx repository for Accounts.
//!
//! Responsibilities:
//! - Translate between DB rows and DomainAccount
//! - Build dynamic queries for filters
//!
//! Notes: keep SQL and mapping here; no business logic.
use async_trait::async_trait;
use sqlx::{PgPool, QueryBuilder};

use crate::domain::account::Account as DomainAccount;
use crate::domain::repository::{AccountRepository, RepoResult};
use crate::models::AccountCategory;
use std::str::FromStr;

#[derive(sqlx::FromRow, Debug)]
struct DbAccountRow {
    id: uuid::Uuid,
    category: String,
    nickname: Option<String>,
    product_name: Option<String>,
    product_id: Option<String>,
    description: Option<String>,
    status: Option<String>,
    account_open_date: Option<chrono::NaiveDate>,
    account_close_date: Option<chrono::NaiveDate>,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
}

fn map_row(row: DbAccountRow) -> RepoResult<DomainAccount> {
    let category = AccountCategory::from_str(&row.category).map_err(|e| {
        crate::domain::repository::RepositoryError::Unexpected(format!(
            "invalid account category '{}': {}",
            row.category, e
        ))
    })?;
    Ok(DomainAccount {
        id: row.id.to_string(),
        category,
        nickname: row.nickname,
        product_name: row.product_name,
        product_id: row.product_id,
        description: row.description,
        status: row.status,
        account_open_date: row.account_open_date,
        account_close_date: row.account_close_date,
        created_at: Some(row.created_at),
        updated_at: Some(row.updated_at),
    })
}

/// sqlx/Postgres implementation of AccountRepository.
/// Owns a connection pool (PgPool) cloned across instances as needed.
#[derive(Clone, Debug)]
pub struct SqlxAccountRepository {
    pool: PgPool,
}

impl SqlxAccountRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
}

#[async_trait]
impl AccountRepository for SqlxAccountRepository {
    #[tracing::instrument(skip(self), fields(account_id=%account_id))]
    async fn get_by_id(&self, account_id: &str) -> RepoResult<Option<DomainAccount>> {
        // Parse UUID early to surface clear error
        let uuid = account_id.parse::<uuid::Uuid>().map_err(|e| {
            crate::domain::repository::RepositoryError::Unexpected(format!(
                "invalid uuid '{}': {}",
                account_id, e
            ))
        })?;

        let row = sqlx::query_as::<_, DbAccountRow>(
            r#"
            SELECT
                id,
                category,
                nickname,
                product_name,
                product_id,
                description,
                status,
                account_open_date,
                account_close_date,
                created_at,
                updated_at
            FROM accounts
            WHERE id = $1
            "#,
        )
        .bind(uuid)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(r) => Ok(Some(map_row(r)?)),
            None => Ok(None),
        }
    }

    #[tracing::instrument(skip(self), fields(limit=?limit, offset=?offset))]
    async fn list(
        &self,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> RepoResult<Vec<DomainAccount>> {
        let l = limit.unwrap_or(50);
        let o = offset.unwrap_or(0);

        let rows = sqlx::query_as::<_, DbAccountRow>(
            r#"
            SELECT
                id,
                category,
                nickname,
                product_name,
                product_id,
                description,
                status,
                account_open_date,
                account_close_date,
                created_at,
                updated_at
            FROM accounts
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(l)
        .bind(o)
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(map_row).collect()
    }

    #[tracing::instrument(skip(self), fields(account_ids=?account_ids, start_date=?start_date, end_date=?end_date, limit=?limit, offset=?offset))]
    async fn list_filtered(
        &self,
        account_ids: Option<&[String]>,
        start_date: Option<chrono::NaiveDate>,
        end_date: Option<chrono::NaiveDate>,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> RepoResult<Vec<DomainAccount>> {
        let l = limit.unwrap_or(50);
        let o = offset.unwrap_or(0);

        let mut qb = QueryBuilder::<sqlx::Postgres>::new(
            r#"
            SELECT
                id,
                category,
                nickname,
                product_name,
                product_id,
                description,
                status,
                account_open_date,
                account_close_date,
                created_at,
                updated_at
            FROM accounts
            "#,
        );

        let mut has_clause = false;

        if let Some(ids) = account_ids {
            let uuids: Vec<uuid::Uuid> = ids
                .iter()
                .filter_map(|s| s.parse::<uuid::Uuid>().ok())
                .collect();
            if !uuids.is_empty() {
                if !has_clause {
                    qb.push(" WHERE ");
                    has_clause = true;
                } else {
                    qb.push(" AND ");
                }
                qb.push("id = ANY(").push_bind(uuids).push(")");
            }
        }

        if let Some(sd) = start_date {
            if !has_clause {
                qb.push(" WHERE ");
                has_clause = true;
            } else {
                qb.push(" AND ");
            }
            qb.push("created_at::date >= ").push_bind(sd);
        }

        if let Some(ed) = end_date {
            if !has_clause {
                qb.push(" WHERE ");
                has_clause = true;
            } else {
                qb.push(" AND ");
            }
            qb.push("created_at::date <= ").push_bind(ed);
        }

        // Read has_clause to avoid unused assignment warning in certain branches
        let _ = has_clause;

        qb.push(" ORDER BY created_at DESC");
        qb.push(" LIMIT ").push_bind(l);
        qb.push(" OFFSET ").push_bind(o);

        let query = qb.build_query_as::<DbAccountRow>();
        let rows: Vec<DbAccountRow> = query.fetch_all(&self.pool).await?;
        rows.into_iter().map(map_row).collect()
    }
}
