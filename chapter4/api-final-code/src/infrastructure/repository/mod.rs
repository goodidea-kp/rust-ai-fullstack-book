/*!
Repository implementations for the infrastructure layer.
Concrete adapters (e.g., sqlx/Postgres) live here and implement domain traits.
*/

pub mod account_repository_sqlx;

pub use account_repository_sqlx::SqlxAccountRepository;

/// Create a Postgres connection pool using sqlx.
/// - database_url: e.g., "postgres://user:pass@localhost:5432/db"
/// - max_connections: cap for pooled connections
pub async fn create_pg_pool(
    database_url: &str,
    max_connections: u32,
) -> crate::domain::repository::RepoResult<sqlx::PgPool> {
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(std::time::Duration::from_secs(10))
        .connect(database_url)
        .await?;
    tracing::info!(
        "Created Postgres pool (max_connections={})",
        max_connections
    );
    Ok(pool)
}

/// Create a Postgres connection pool using database URL from an environment variable.
/// - env_key: name of the environment variable containing the URL
/// - max_connections: cap for pooled connections
pub async fn create_pg_pool_from_env(
    env_key: &str,
    max_connections: u32,
) -> crate::domain::repository::RepoResult<sqlx::PgPool> {
    let url = std::env::var(env_key).map_err(|_| {
        crate::domain::repository::RepositoryError::Config(format!(
            "Environment variable not set: {}",
            env_key
        ))
    })?;
    tracing::info!("Creating Postgres pool from env var: {}", env_key);
    create_pg_pool(&url, max_connections).await
}

/// Simple health check to verify DB connectivity by executing a lightweight query.
pub async fn ping_pool(pool: &sqlx::PgPool) -> crate::domain::repository::RepoResult<()> {
    sqlx::query("SELECT 1").execute(pool).await.map(|_| ())?;
    tracing::info!("Database ping successful");
    Ok(())
}

/// Helper to construct a DynAccountRepository backed by sqlx/Postgres.
pub fn make_account_repository(
    pool: sqlx::PgPool,
) -> crate::domain::repository::DynAccountRepository {
    std::sync::Arc::new(SqlxAccountRepository::new(pool))
}

impl From<sqlx::Error> for crate::domain::repository::RepositoryError {
    fn from(err: sqlx::Error) -> Self {
        crate::domain::repository::RepositoryError::Database(err.to_string())
    }
}
