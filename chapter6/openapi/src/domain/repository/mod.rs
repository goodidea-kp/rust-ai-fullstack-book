/*!
Repository contracts for the domain layer.

- Purpose: Define data access interfaces decoupled from infrastructure.
- Note: Keep free of concrete DB/HTTP dependencies.
*/

pub mod account_repository;

pub use account_repository::AccountRepository;

pub type DynAccountRepository = std::sync::Arc<dyn AccountRepository>;

pub type RepoResult<T> = Result<T, RepositoryError>;

#[derive(Debug)]
pub enum RepositoryError {
    Database(String),
    Config(String),
    Unexpected(String),
}

impl std::fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RepositoryError::Database(msg) => write!(f, "Database error: {}", msg),
            RepositoryError::Config(msg) => write!(f, "Configuration error: {}", msg),
            RepositoryError::Unexpected(msg) => write!(f, "Repository error: {}", msg),
        }
    }
}

impl std::error::Error for RepositoryError {}

impl From<std::env::VarError> for RepositoryError {
    fn from(err: std::env::VarError) -> Self {
        RepositoryError::Config(err.to_string())
    }
}
