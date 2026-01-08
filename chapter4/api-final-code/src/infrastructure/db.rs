/*!
Database initialization and migrations (Postgres).

- Uses refinery with embedded SQL migrations from ./migrations
- Runs synchronously via `postgres` driver inside a Tokio blocking task
*/

use crate::domain::repository::{RepoResult, RepositoryError};

mod embedded {
    use refinery::embed_migrations;
    embed_migrations!("./migrations");
}

/// Run embedded migrations against the provided Postgres database URL.
/// Executes in a blocking thread to avoid stalling the async runtime.
#[tracing::instrument(skip(db_url))]
pub async fn run_migrations(db_url: &str) -> RepoResult<()> {
    tracing::info!("Running database migrations");
    let url = db_url.to_owned();
    let res = tokio::task::spawn_blocking(move || -> RepoResult<()> {
        let mut client = postgres::Client::connect(&url, postgres::NoTls)
            .map_err(|e| RepositoryError::Database(format!("connect error: {e}")))?;
        embedded::migrations::runner()
            .run(&mut client)
            .map_err(|e| RepositoryError::Database(format!("migration error: {e}")))?;
        Ok(())
    })
    .await
    .map_err(|e| RepositoryError::Unexpected(format!("migration task join error: {e}")))?;
    match res {
        Ok(()) => {
            tracing::info!("Database migrations completed successfully");
            Ok(())
        }
        Err(e) => Err(e),
    }
}

/// Run migrations by reading the database URL from an environment variable (e.g., "DATABASE_URL")
#[tracing::instrument(skip(env_key))]
pub async fn run_migrations_from_env(env_key: &str) -> RepoResult<()> {
    tracing::info!("Running database migrations using env var: {}", env_key);
    let url = std::env::var(env_key).map_err(|_| {
        RepositoryError::Config(format!("Environment variable not set: {}", env_key))
    })?;
    run_migrations(&url).await
}
