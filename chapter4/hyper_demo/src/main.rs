use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper::body::{Bytes, Incoming};
use http_body_util::{BodyExt, Full};
use hyper_util::rt::TokioIo;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::signal;
use tokio::sync::{broadcast, RwLock};
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub use_case_handle: UseCaseHandle,
}

// -------------------------
// Domain and Use Case Layer
// -------------------------
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct EntityDto {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct CreateEntityRequest {
    pub name: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct UpdateEntityRequest {
    pub name: Option<String>,
}

#[derive(Clone)]
pub struct UseCaseHandle {
    store: Arc<RwLock<HashMap<String, EntityDto>>>,
}

impl UseCaseHandle {
    pub fn new_with_dummy() -> Self {
        let mut map = HashMap::new();
        let id = Uuid::new_v4().to_string();
        map.insert(
            id.clone(),
            EntityDto {
                id,
                name: "sample entity".to_string(),
            },
        );
        Self {
            store: Arc::new(RwLock::new(map)),
        }
    }

    pub async fn create_entity(
        &self,
        req: CreateEntityRequest,
    ) -> Result<EntityDto, String> {
        let id = Uuid::new_v4().to_string();
        let dto = EntityDto {
            id: id.clone(),
            name: req.name,
        };
        let mut guard = self.store.write().await;
        guard.insert(id.clone(), dto.clone());
        Ok(dto)
    }

    pub async fn get_entity(&self, id: String) -> Result<EntityDto, String> {
        let guard = self.store.read().await;
        guard
            .get(&id)
            .cloned()
            .ok_or_else(|| format!("Entity {} not found", id))
    }

    pub async fn update_entity(
        &self,
        id: String,
        req: UpdateEntityRequest,
    ) -> Result<EntityDto, String> {
        let mut guard = self.store.write().await;
        let entity = guard.get_mut(&id).ok_or_else(|| format!("Entity {} not found", id))?;
        if let Some(name) = req.name {
            entity.name = name;
        }
        Ok(entity.clone())
    }

    pub async fn delete_entity(&self, id: String) -> Result<(), String> {
        let mut guard = self.store.write().await;
        guard
            .remove(&id)
            .map(|_| ())
            .ok_or_else(|| format!("Entity {} not found", id))
    }
}

pub async fn start_server(
    addr: SocketAddr,
    use_case_handle: UseCaseHandle,
    mut shutdown_rx: broadcast::Receiver<()>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let listener = TcpListener::bind(addr).await?;
    println!("HTTP server listening on http://{}", addr);

    let state = Arc::new(AppState { use_case_handle });

    loop {//infinite loop to handle logic: “wait next incoming request”
        tokio::select! {
            result = listener.accept() => {
                let (stream, _) = match result {
                    Ok(pair) => pair,
                    Err(e) => {
                        eprintln!("Accept error: {}", e);
                        continue;
                    }
                };
                let io = TokioIo::new(stream);
                let state = state.clone();

                tokio::spawn(async move {//spawn a new task for a current request
                    if let Err(err) = http1::Builder::new()
                        .serve_connection(io, service_fn(move |req| {
                            handle_request(req, state.clone())
                        }))
                        .await
                    {
                        eprintln!("Error serving connection: {:?}", err);
                    }
                });
            }

            _ = shutdown_rx.recv() => {// wait for graceful shutdown signal
                println!("HTTP server shutting down");
                break;
            }
        }
    }

    Ok(())
}

async fn handle_request(
    req: Request<Incoming>,//Incoming is some form data container from Hyper framework
    state: Arc<AppState>,//Use of Arc<T> [increase a reference counter, but without cloning a type T, in our case is AppState]
) -> Result<Response<Full<Bytes>>, hyper::Error> {
    // Avoid borrowing issues by cloning method and path first
    let method = req.method().clone();
    let path = req.uri().path().to_string();

    let response = match (method, path.as_str()) {
        (Method::GET, "/") => {//mapping request to a specific handler
            json_response(StatusCode::OK, serde_json::json!({
                "message": "API example from book about Rust!",
                "version": "1.0.0"
            }))
        }

        (Method::GET, "/health") => {
            json_response(StatusCode::OK, serde_json::json!({
                "status": "healthy"
            }))
        }

        (Method::POST, "/entities") => {
            create_entity(req, state).await
        }

        (Method::GET, path) if path.starts_with("/entities/") => {
            let id = path.trim_start_matches("/entities/");
            get_entity(id, state).await
        }

        (Method::PUT, path) if path.starts_with("/entities/") => {
            let id = path.trim_start_matches("/entities/");
            update_entity(id, req, state).await
        }

        (Method::DELETE, path) if path.starts_with("/entities/") => {
            let id = path.trim_start_matches("/entities/");
            delete_entity(id, state).await
        }

        _ => {
            json_response(StatusCode::NOT_FOUND, serde_json::json!({
                "error": "Not found"
            }))
        }
    };

    Ok(response)
}

async fn create_entity(
    req: Request<Incoming>,
    state: Arc<AppState>,
) -> Response<Full<Bytes>> {
    // Read body
    let body = match req.collect().await {
        Ok(collected) => collected.to_bytes(),
        Err(_) => {
            return json_response(StatusCode::BAD_REQUEST, serde_json::json!({
                "error": "Failed to read body"
            }));
        }
    };

    // Parse JSON
    let request: CreateEntityRequest = match serde_json::from_slice(&body) {
        Ok(req) => req,
        Err(e) => {
            return json_response(StatusCode::BAD_REQUEST, serde_json::json!({
                "error": format!("Invalid JSON: {}", e)
            }));
        }
    };

    // Call use case
    match state.use_case_handle.create_entity(request).await {
        Ok(dto) => json_response(StatusCode::CREATED, dto),
        Err(e) => json_response(StatusCode::INTERNAL_SERVER_ERROR, serde_json::json!({
            "error": e
        })),
    }
}

async fn get_entity(
    id: &str,
    state: Arc<AppState>,
) -> Response<Full<Bytes>> {
    match state.use_case_handle.get_entity(id.to_string()).await {
        Ok(dto) => json_response(StatusCode::OK, dto),
        Err(e) if e.contains("not found") => {
            json_response(StatusCode::NOT_FOUND, serde_json::json!({
                "error": e
            }))
        }
        Err(e) => json_response(StatusCode::INTERNAL_SERVER_ERROR, serde_json::json!({
            "error": e
        })),
    }
}

async fn update_entity(
    id: &str,
    req: Request<Incoming>,
    state: Arc<AppState>,
) -> Response<Full<Bytes>> {
    let body = match req.collect().await {
        Ok(collected) => collected.to_bytes(),
        Err(_) => {
            return json_response(StatusCode::BAD_REQUEST, serde_json::json!({
                "error": "Failed to read body"
            }));
        }
    };

    let request: UpdateEntityRequest = match serde_json::from_slice(&body) {
        Ok(req) => req,
        Err(e) => {
            return json_response(StatusCode::BAD_REQUEST, serde_json::json!({
                "error": format!("Invalid JSON: {}", e)
            }));
        }
    };

    match state.use_case_handle.update_entity(id.to_string(), request).await {
        Ok(dto) => json_response(StatusCode::OK, dto),
        Err(e) if e.contains("not found") => {
            json_response(StatusCode::NOT_FOUND, serde_json::json!({
                "error": e
            }))
        }
        Err(e) => json_response(StatusCode::INTERNAL_SERVER_ERROR, serde_json::json!({
            "error": e
        })),
    }
}

async fn delete_entity(
    id: &str,
    state: Arc<AppState>,
) -> Response<Full<Bytes>> {
    match state.use_case_handle.delete_entity(id.to_string()).await {
        Ok(_) => json_response(StatusCode::NO_CONTENT, serde_json::json!({})),
        Err(e) if e.contains("not found") => {
            json_response(StatusCode::NOT_FOUND, serde_json::json!({
                "error": e
            }))
        }
        Err(e) => json_response(StatusCode::INTERNAL_SERVER_ERROR, serde_json::json!({
            "error": e
        })),
    }
}

fn json_response<T: serde::Serialize>(
    status: StatusCode,
    body: T,
) -> Response<Full<Bytes>> {
    let json = serde_json::to_string(&body).unwrap();

    Response::builder()
        .status(status)
        .header("Content-Type", "application/json")
        .body(Full::new(Bytes::from(json)))
        .unwrap()
}

// -------------------------
// Runtime entry point
// -------------------------
#[tokio::main(flavor = "multi_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr: SocketAddr = "127.0.0.1:3000".parse()?;
    let use_case = UseCaseHandle::new_with_dummy();
    let (shutdown_tx, shutdown_rx) = broadcast::channel(1);

    // Spawn server
    let server_task = tokio::spawn(start_server(addr, use_case.clone(), shutdown_rx));

    // Wait for Ctrl+C
    println!("Press Ctrl+C to stop the server");
    signal::ctrl_c().await?;
    let _ = shutdown_tx.send(());

    // Wait for server to finish
    if let Err(e) = server_task.await? {
        eprintln!("Server error: {}", e);
    }

    Ok(())
}