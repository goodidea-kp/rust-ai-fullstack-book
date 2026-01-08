use std::net::SocketAddr;
use std::sync::Arc;
use axum::{Router, routing::get};

#[derive(Clone)]
struct AppState {
    version: String,
}

#[tokio::main]
async fn main() {
    let state = Arc::new(AppState { version: "1.0".into() });

    let app: Router = Router::new()
        .route("/", get(|| async { "Hello" }))
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");
    axum::serve(listener, app)
        .await
        .expect("server error");
}