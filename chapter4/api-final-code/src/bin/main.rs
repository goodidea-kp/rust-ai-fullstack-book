#![allow(clippy::module_name_repetitions)]
//! Composition root (main).
//!
//! - Sets up logging, DB, runs migrations.
//! - Wires Repository → Service → HTTP ApiImpl.
//! - Keeps main thin to reduce cognitive load.
use openapi::domain::repository::DynAccountRepository;
use openapi::domain::service::{DefaultAccountService, DynAccountService, NoopAccountService};
use openapi::infrastructure::{
    create_pg_pool_from_env, make_account_repository, run_migrations_from_env,
};
use std::sync::Arc;
use axum::routing::get;

#[path = "interface/http/api_impl.rs"]
mod api_impl;

//// API implementation moved to interface/http/api_impl.rs

//// mapping moved to interface/http/api_impl.rs

#[tokio::main]
async fn main() {
    // Initialize tracing subscriber for logs
    let _ = tracing_subscriber::fmt::try_init();

    tracing::info!("Server starting...");

    // Initialize storage-backed service if possible, otherwise fall back to NoopAccountService
    let svc: DynAccountService = match run_migrations_from_env("DATABASE_URL").await {
        Ok(()) => match create_pg_pool_from_env("DATABASE_URL", 5).await {
            Ok(pool) => {
                let repo: DynAccountRepository = make_account_repository(pool);
                Arc::new(DefaultAccountService::new(repo))
            }
            Err(e) => {
                tracing::warn!("Failed to create Postgres pool: {}", e);
                Arc::new(NoopAccountService)
            }
        },
        Err(e) => {
            tracing::warn!("Migrations skipped or failed: {}", e);
            Arc::new(NoopAccountService)
        }
    };

    // Create the API implementation
    let api_impl = Arc::new(api_impl::ApiImpl::new(svc));

    // Create the router with your endpoints and a simple health-check
    let app = openapi::server::new(api_impl)
        .route("/health", get(|| async { "OK" }));

    // Bind to address (PORT env var supported; default 3000)
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();

    tracing::info!("listening on {}", listener.local_addr().unwrap());

    // Run the server with graceful shutdown
    if let Err(e) = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
    {
        tracing::error!("server error: {}", e);
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            tracing::info!("received Ctrl+C signal, shutting down");
        },
        _ = terminate => {
            tracing::info!("received terminate signal, shutting down");
        },
    }
}
