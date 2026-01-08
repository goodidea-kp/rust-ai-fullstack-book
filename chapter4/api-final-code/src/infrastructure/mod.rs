/*!
Infrastructure layer

- Purpose: Implement repositories, external services, DB access, caches, etc.
- Adapters in this layer will implement application layer traits.
- Concrete technology selections (e.g., sqlx, Postgres, caches) will be added in S1.2+ and S2.x.
*/

/* Repositories (infrastructure adapters) */
pub mod repository;
/* Database (pool and migrations) */
pub mod db;

pub use crate::domain::repository::{DynAccountRepository, RepoResult, RepositoryError};
pub use db::{run_migrations, run_migrations_from_env};
pub use repository::{
    SqlxAccountRepository, create_pg_pool, create_pg_pool_from_env, make_account_repository,
    ping_pool,
};
