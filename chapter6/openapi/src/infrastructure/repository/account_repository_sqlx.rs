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
use crate::domain::repository::account_repository::{LoanDetails, UserContext};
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

#[derive(sqlx::FromRow, Debug)]
struct DbLoanDetailsRow {
    annual_percentage_rate: Option<f64>,
    principal_balance: Option<f64>,
    escrow_balance: Option<f64>,
    original_principal: Option<f64>,
    originating_date: Option<chrono::NaiveDate>,
    loan_term: Option<i32>,
    total_number_of_payments: Option<i32>,
    next_payment_amount: Option<f64>,
    next_payment_date: Option<chrono::NaiveDate>,
    payment_frequency: Option<String>,
    pay_off_amount: Option<f64>,
    last_payment_amount: Option<f64>,
    last_payment_date: Option<chrono::NaiveDate>,
    maturity_date: Option<chrono::NaiveDate>,
    interest_paid_year_to_date: Option<f64>,
    loan_provider_name: Option<String>,
}

fn map_loan_row(r: DbLoanDetailsRow) -> LoanDetails {
    LoanDetails {
        annual_percentage_rate: r.annual_percentage_rate,
        principal_balance: r.principal_balance,
        escrow_balance: r.escrow_balance,
        original_principal: r.original_principal,
        originating_date: r.originating_date,
        loan_term: r.loan_term,
        total_number_of_payments: r.total_number_of_payments,
        next_payment_amount: r.next_payment_amount,
        next_payment_date: r.next_payment_date,
        payment_frequency: r.payment_frequency,
        pay_off_amount: r.pay_off_amount,
        last_payment_amount: r.last_payment_amount,
        last_payment_date: r.last_payment_date,
        maturity_date: r.maturity_date,
        interest_paid_year_to_date: r.interest_paid_year_to_date,
        loan_provider_name: r.loan_provider_name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_loan_row_maps_all_fields() {
        let sample_date = chrono::NaiveDate::from_ymd_opt(2025, 12, 7).unwrap();
        let originating = chrono::NaiveDate::from_ymd_opt(2025, 10, 28).unwrap();
        let maturity = chrono::NaiveDate::from_ymd_opt(2030, 1, 1).unwrap();

        let row = DbLoanDetailsRow {
            annual_percentage_rate: Some(8.36),
            principal_balance: Some(10223.6),
            escrow_balance: Some(123.45),
            original_principal: Some(12268.32),
            originating_date: Some(originating),
            loan_term: Some(360),
            total_number_of_payments: Some(360),
            next_payment_amount: Some(273.6),
            next_payment_date: Some(sample_date),
            payment_frequency: Some("MONTHLY".to_string()),
            pay_off_amount: Some(10734.78),
            last_payment_amount: Some(250.0),
            last_payment_date: Some(sample_date),
            maturity_date: Some(maturity),
            interest_paid_year_to_date: Some(99.99),
            loan_provider_name: Some("RUST Bank".to_string()),
        };

        let details = map_loan_row(row);

        assert_eq!(details.annual_percentage_rate, Some(8.36));
        assert_eq!(details.principal_balance, Some(10223.6));
        assert_eq!(details.escrow_balance, Some(123.45));
        assert_eq!(details.original_principal, Some(12268.32));
        assert_eq!(details.originating_date, Some(originating));
        assert_eq!(details.loan_term, Some(360));
        assert_eq!(details.total_number_of_payments, Some(360));
        assert_eq!(details.next_payment_amount, Some(273.6));
        assert_eq!(details.next_payment_date, Some(sample_date));
        assert_eq!(details.payment_frequency.as_deref(), Some("MONTHLY"));
        assert_eq!(details.pay_off_amount, Some(10734.78));
        assert_eq!(details.last_payment_amount, Some(250.0));
        assert_eq!(details.last_payment_date, Some(sample_date));
        assert_eq!(details.maturity_date, Some(maturity));
        assert_eq!(details.interest_paid_year_to_date, Some(99.99));
        assert_eq!(details.loan_provider_name.as_deref(), Some("RUST Bank"));
    }

    #[test]
    fn map_account_row_sets_timestamps() {
        let now = chrono::Utc::now();
        let earlier = now - chrono::Duration::hours(1);

        let row = DbAccountRow {
            id: uuid::Uuid::new_v4(),
            category: "LoanAccount".to_string(),
            nickname: Some("loan".to_string()),
            product_name: Some("home loans".to_string()),
            product_id: Some("123".to_string()),
            description: Some("Loans".to_string()),
            status: Some("OPEN".to_string()),
            account_open_date: None,
            account_close_date: None,
            created_at: earlier,
            updated_at: now,
        };

        let domain = map_row(row).expect("map_row");
        assert_eq!(domain.created_at, Some(earlier));
        assert_eq!(domain.updated_at, Some(now));
    }
}

fn map_row(row: DbAccountRow) -> RepoResult<DomainAccount> {
    // Accept both FDX underscore form (e.g., "LOAN_ACCOUNT") and camel-case seeds (e.g., "LoanAccount").
    let category = match AccountCategory::from_str(&row.category) {
        Ok(cat) => cat,
        Err(_) => match row.category.as_str() {
            "LoanAccount" => AccountCategory::LoanAccount,
            "LocAccount" | "LineOfCreditAccount" => AccountCategory::LocAccount,
            "AnnuityAccount" => AccountCategory::AnnuityAccount,
            other => {
                return Err(crate::domain::repository::RepositoryError::Unexpected(
                    format!(
                        "invalid account category '{}': Value not valid: {}",
                        other, other
                    ),
                ));
            }
        },
    };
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
    #[tracing::instrument(skip(self), fields(account_id=%account_id, user_id=%ctx.user_id))]
    async fn get_by_id(
        &self,
        ctx: &UserContext,
        account_id: &str,
    ) -> RepoResult<Option<DomainAccount>> {
        // Parse UUIDs early to surface clear errors
        let uuid = account_id.parse::<uuid::Uuid>().map_err(|e| {
            crate::domain::repository::RepositoryError::Unexpected(format!(
                "invalid uuid '{}': {}",
                account_id, e
            ))
        })?;
        let user_uuid = ctx.user_id.parse::<uuid::Uuid>().map_err(|e| {
            crate::domain::repository::RepositoryError::Unexpected(format!(
                "invalid user_id '{}': {}",
                ctx.user_id, e
            ))
        })?;

        // Primary: scoped by user_id
        let row_scoped = sqlx::query_as::<_, DbAccountRow>(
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
            WHERE id = $1 AND user_id = $2
            "#,
        )
        .bind(uuid)
        .bind(user_uuid)
        .fetch_optional(&self.pool)
        .await?;

        match row_scoped {
            Some(r) => Ok(Some(map_row(r)?)),
            None => Ok(None),
        }
    }

    #[tracing::instrument(skip(self), fields(user_id=%ctx.user_id, limit=?limit, offset=?offset))]
    async fn list(
        &self,
        ctx: &UserContext,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> RepoResult<Vec<DomainAccount>> {
        let l = limit.unwrap_or(50);
        let o = offset.unwrap_or(0);
        let user_uuid = ctx.user_id.parse::<uuid::Uuid>().map_err(|e| {
            crate::domain::repository::RepositoryError::Unexpected(format!(
                "invalid user_id '{}': {}",
                ctx.user_id, e
            ))
        })?;

        // Primary: scoped by user_id
        let rows_scoped = sqlx::query_as::<_, DbAccountRow>(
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
            WHERE user_id = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(user_uuid)
        .bind(l)
        .bind(o)
        .fetch_all(&self.pool)
        .await?;

        let rows = rows_scoped;

        rows.into_iter().map(map_row).collect()
    }

    #[tracing::instrument(skip(self), fields(account_id=%account_id, user_id=%ctx.user_id))]
    async fn get_loan_details(
        &self,
        ctx: &UserContext,
        account_id: &str,
    ) -> RepoResult<Option<LoanDetails>> {
        let uuid = account_id.parse::<uuid::Uuid>().map_err(|e| {
            crate::domain::repository::RepositoryError::Unexpected(format!(
                "invalid uuid '{}': {}",
                account_id, e
            ))
        })?;
        let user_uuid = ctx.user_id.parse::<uuid::Uuid>().map_err(|e| {
            crate::domain::repository::RepositoryError::Unexpected(format!(
                "invalid user_id '{}': {}",
                ctx.user_id, e
            ))
        })?;

        let row = sqlx::query_as::<_, DbLoanDetailsRow>(
            r#"
            SELECT
                la.annual_percentage_rate,
                la.principal_balance,
                la.escrow_balance,
                la.original_principal,
                la.originating_date,
                la.loan_term,
                la.total_number_of_payments,
                la.next_payment_amount,
                la.next_payment_date,
                la.payment_frequency,
                la.pay_off_amount,
                la.last_payment_amount,
                la.last_payment_date,
                la.maturity_date,
                la.interest_paid_year_to_date,
                la.loan_provider_name
            FROM loan_accounts la
            JOIN accounts a ON a.id = la.account_id
            WHERE la.account_id = $1 AND a.user_id = $2
            "#,
        )
        .bind(uuid)
        .bind(user_uuid)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(map_loan_row))
    }

    #[tracing::instrument(skip(self), fields(user_id=%ctx.user_id, account_ids=?account_ids, start_date=?start_date, end_date=?end_date, limit=?limit, offset=?offset))]
    async fn list_filtered(
        &self,
        ctx: &UserContext,
        account_ids: Option<&[String]>,
        start_date: Option<chrono::NaiveDate>,
        end_date: Option<chrono::NaiveDate>,
        category: Option<AccountCategory>,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> RepoResult<Vec<DomainAccount>> {
        let l = limit.unwrap_or(50);
        let o = offset.unwrap_or(0);
        let user_uuid = ctx.user_id.parse::<uuid::Uuid>().map_err(|e| {
            crate::domain::repository::RepositoryError::Unexpected(format!(
                "invalid user_id '{}': {}",
                ctx.user_id, e
            ))
        })?;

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
            WHERE user_id = 
            "#,
        );
        qb.push_bind(user_uuid);

        if let Some(ids) = account_ids {
            let uuids: Vec<uuid::Uuid> = ids
                .iter()
                .filter_map(|s| s.parse::<uuid::Uuid>().ok())
                .collect();
            if !uuids.is_empty() {
                qb.push(" AND id = ANY(").push_bind(uuids).push(")");
            }
        }

        if let Some(sd) = start_date {
            qb.push(" AND created_at::date >= ").push_bind(sd);
        }

        if let Some(ed) = end_date {
            qb.push(" AND created_at::date <= ").push_bind(ed);
        }

        if let Some(cat) = category {
            // Support both possible stored representations in DB:
            // - FDX enum with underscores (e.g., "LOC_ACCOUNT")
            // - CamelCase variant used by some seeds (e.g., "LineOfCreditAccount" or "LocAccount")
            let camel = match cat {
                AccountCategory::LoanAccount => "LoanAccount".to_string(),
                AccountCategory::LocAccount => "LocAccount".to_string(),
                AccountCategory::AnnuityAccount => "AnnuityAccount".to_string(),
                // Fallback to the enum's Display as-is
                _ => cat.to_string(),
            };
            // The enum's Display (could be either camel or FDX underscore form depending on codegen)
            let display = cat.to_string();
            // Deduplicate if both are same
            let mut candidates = vec![display.clone()];
            if camel != display {
                candidates.push(camel);
            }
            qb.push(" AND category = ANY(")
                .push_bind(candidates)
                .push(")");
        }

        qb.push(" ORDER BY created_at DESC");
        qb.push(" LIMIT ").push_bind(l);
        qb.push(" OFFSET ").push_bind(o);

        let query = qb.build_query_as::<DbAccountRow>();
        let rows_scoped: Vec<DbAccountRow> = query.fetch_all(&self.pool).await?;
        rows_scoped.into_iter().map(map_row).collect()
    }
}
