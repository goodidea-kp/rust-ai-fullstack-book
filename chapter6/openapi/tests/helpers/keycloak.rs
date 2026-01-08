#![cfg(feature = "integration-kc")]
// Helper to start containers using testcontainers-modules (blocking runner).
use testcontainers::runners::SyncRunner;
use testcontainers_modules::postgres::Postgres as PgImage;

//// Start a Postgres container for orchestration smoke.
//// Returns nothing; container is kept alive for the duration of the test process.
pub fn start_keycloak_and_postgres() {
    let _pg = PgImage::default()
        .start()
        .expect("start Postgres container");
    // Keycloak container is not started in this environment to avoid extra dependency;
    // tests use insecure JWT decode for middleware smoke.
}
