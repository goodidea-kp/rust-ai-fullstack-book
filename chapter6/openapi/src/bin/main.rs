#![allow(clippy::module_name_repetitions)]
//! Composition root (main).
//!
//! - Sets up logging, DB, runs migrations.
//! - Wires Repository → Service → HTTP ApiImpl.
//! - Keeps main thin to reduce cognitive load.
use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{get, get_service},
};
use http::HeaderName;
use http::header::{AUTHORIZATION, CONTENT_TYPE};
use openapi::domain::repository::DynAccountRepository;
use openapi::domain::service::{DefaultAccountService, DynAccountService, NoopAccountService};
use openapi::infrastructure::{
    create_pg_pool_from_env, make_account_repository, run_migrations_from_env,
};
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};

#[path = "interface/http/api_impl.rs"]
mod api_impl;

//// API implementation moved to interface/http/api_impl.rs

//// mapping moved to interface/http/api_impl.rs

#[tokio::main]
async fn main() {
    // Initialize tracing subscriber for logs
    let _ = tracing_subscriber::fmt::try_init();

    let _ = dotenvy::dotenv();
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

    // Configure CORS from env (CORS_ORIGIN) with sensible dev defaults
    let cors = {
        let cors_origin =
            std::env::var("CORS_ORIGIN").unwrap_or_else(|_| "http://localhost:8080".to_string());
        let allow_origin = cors_origin.parse::<http::HeaderValue>().ok();

        let base = CorsLayer::new()
            .allow_methods([
                http::Method::GET,
                http::Method::POST,
                http::Method::PUT,
                http::Method::DELETE,
                http::Method::OPTIONS,
            ])
            // Allow the headers used by the FDX spec and our frontend
            .allow_headers([
                AUTHORIZATION,
                CONTENT_TYPE,
                HeaderName::from_static("accept"),
                HeaderName::from_static("x-fapi-interaction-id"),
            ])
            // Expose the interaction id so the frontend can read it
            .expose_headers([HeaderName::from_static("x-fapi-interaction-id")])
            .allow_credentials(true);

        match allow_origin {
            Some(origin) => base.allow_origin(origin),
            None => base.allow_origin(Any),
        }
    };

    // Build auth state and layer (protects API routes while keeping /health public)
    let auth_state = openapi::middleware::auth::build_state_from_env();
    let protected = openapi::server::new(api_impl)
        // Enforce FDX route-level scopes (runs after auth since auth layer is added last)
        .layer(axum::middleware::from_fn(
            openapi::middleware::scopes::enforce_scopes_from_path,
        ))
        // Authenticate all API routes (health remains public outside this router)
        .layer(from_fn_with_state(
            auth_state.clone(),
            openapi::middleware::auth::authenticate,
        ));

    // Static assets (SPA) served from STATIC_DIR or default ../frontend/dist with index.html fallback
    let static_dir = std::env::var("STATIC_DIR").unwrap_or_else(|_| "../frontend/dist".to_string());
    let assets_dir =
        std::env::var("ASSETS_DIR").unwrap_or_else(|_| "../frontend/assets".to_string());
    let index_html = format!("{}/index.html", static_dir);
    let files = ServeDir::new(&static_dir).not_found_service(ServeFile::new(index_html));

    // Create the router with your endpoints and a simple health-check
    let app = Router::new()
        .merge(protected)
        .route("/health", get(|| async { "OK" }))
        // Serve common static assets explicitly
        .route_service(
            "/favicon.ico",
            get_service(ServeFile::new(format!("{}/favicon.ico", assets_dir))),
        )
        .nest_service(
            "/assets",
            get_service(ServeDir::new(format!("{}", assets_dir))),
        )
        // SPA fallback for everything else (index.html)
        .fallback_service(get_service(files))
        .layer(cors);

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
