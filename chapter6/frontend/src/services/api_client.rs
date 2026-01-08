use gloo_console::log;
use gloo_net::http::Request;
use gloo_storage::{SessionStorage, Storage};
use serde::Serialize;
use serde::de::DeserializeOwned;
use uuid::Uuid;

/// Standardized API error used by the client
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    pub status: u16,
    pub code: String,
    pub message: String,
}

#[derive(serde::Deserialize)]
struct ErrorEnvelope {
    error: ErrorBody,
}

#[derive(serde::Deserialize)]
struct ErrorBody {
    code: String,
    message: String,
    #[allow(dead_code)]
    details: Option<serde_json::Value>,
}

pub struct ApiClient {
    base_url: String,
}

impl ApiClient {
    pub fn new() -> Self {
        // Read compile-time base; default to relative to work in tests.
        let env_base = option_env!("API_BASE_URL").unwrap_or("/fdx/v6").to_string();

        // Determine final base:
        // - If absolute (http/https), keep as-is and rely on backend CORS.
        // - If relative, keep relative (same-origin or dev proxy).
        let base = env_base;

        Self { base_url: base }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Generate an x-fapi-interaction-id for every request
    fn interaction_id() -> String {
        Uuid::new_v4().to_string()
    }

    /// Read the Authorization header from session storage if present
    fn auth_header() -> Option<String> {
        // Use raw Web Storage to be compatible with tests which set plain strings (no JSON quoting)
        let storage = web_sys::window()
            .and_then(|w| w.session_storage().ok())
            .flatten();

        if let Some(s) = storage {
            if let Ok(Some(raw)) = s.get_item("access_token") {
                let token = raw.trim_matches('"').to_string();
                if !token.is_empty() {
                    return Some(format!("Bearer {}", token));
                }
            }
        }
        None
    }

    /// Build a header value that unions 'scope' and 'realm_access.roles' from the access token.
    fn requested_scopes_header_value() -> Option<String> {
        // Read token from sessionStorage (raw string)
        let storage = web_sys::window()
            .and_then(|w| w.session_storage().ok())
            .flatten();
        let token = storage
            .and_then(|s| s.get_item("access_token").ok().flatten())
            .map(|raw| raw.trim_matches('"').to_string())?;

        // Decode JWT payload
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() < 2 {
            return None;
        }
        let payload_b64 = parts[1];
        let decoded = {
            use base64::Engine;
            let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;
            engine.decode(payload_b64).ok()?
        };
        let payload: serde_json::Value = serde_json::from_slice(&decoded).ok()?;

        // Collect scopes from `scope` string and `scopes` array (if present)
        let mut set: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        if let Some(scope_str) = payload.get("scope").and_then(|v| v.as_str()) {
            for s in scope_str.split_whitespace() {
                if !s.is_empty() {
                    set.insert(s.to_string());
                }
            }
        }
        if let Some(arr) = payload.get("scopes").and_then(|v| v.as_array()) {
            for v in arr {
                if let Some(s) = v.as_str() {
                    if !s.is_empty() {
                        set.insert(s.to_string());
                    }
                }
            }
        }
        // Append roles from `realm_access.roles`
        if let Some(roles) = payload
            .get("realm_access")
            .and_then(|r| r.get("roles"))
            .and_then(|v| v.as_array())
        {
            for r in roles {
                if let Some(s) = r.as_str() {
                    if !s.is_empty() {
                        set.insert(s.to_string());
                    }
                }
            }
        }

        if set.is_empty() {
            None
        } else {
            Some(set.into_iter().collect::<Vec<_>>().join(" "))
        }
    }

    fn join_url(&self, path: &str) -> String {
        format!(
            "{}/{}",
            self.base_url.trim_end_matches('/'),
            path.trim_start_matches('/')
        )
    }

    fn map_http_error(status: u16, body_text: &str) -> ApiError {
        // Try to parse standardized error first
        if let Ok(env) = serde_json::from_str::<ErrorEnvelope>(body_text) {
            return ApiError {
                status,
                code: env.error.code,
                message: env.error.message,
            };
        }

        // Fallbacks by status class
        match status {
            401 => ApiError {
                status,
                code: "UNAUTHORIZED".into(),
                message: "Unauthorized. Please log in again.".into(),
            },
            403 => ApiError {
                status,
                code: "FORBIDDEN".into(),
                message: "Insufficient permissions".into(),
            },
            404 => ApiError {
                status,
                code: "NOT_FOUND".into(),
                message: "Resource not found".into(),
            },
            500..=599 => ApiError {
                status,
                code: "INTERNAL_ERROR".into(),
                message: "Server error, please try again".into(),
            },
            _ => ApiError {
                status,
                code: "ERROR".into(),
                message: if body_text.is_empty() {
                    "Request failed".into()
                } else {
                    body_text.to_string()
                },
            },
        }
    }

    async fn handle_unauthorized_side_effects() {
        // Clear session and navigate to /login
        let _ = SessionStorage::delete("access_token");
        let _ = SessionStorage::delete("expires_at_ms");
        let _ = SessionStorage::delete("pkce_state");
        let _ = SessionStorage::delete("pkce_verifier");

        if let Some(w) = web_sys::window() {
            let _ = w.location().set_href("/login");
        }
    }

    async fn send<T, B>(&self, method: &str, path: &str, body: Option<&B>) -> Result<T, ApiError>
    where
        T: DeserializeOwned + 'static,
        B: Serialize + ?Sized,
    {
        let url = self.join_url(path);
        let x_fapi = Self::interaction_id();
        log!(format!("[api_client] {} {}", method, url));

        // Build request by method
        let mut req = match method {
            "GET" => Request::get(&url),
            "POST" => Request::post(&url),
            "PUT" => Request::put(&url),
            "DELETE" => Request::delete(&url),
            m => {
                let err = ApiError {
                    status: 0,
                    code: "INVALID_METHOD".into(),
                    message: format!("Unsupported method: {}", m),
                };
                return Err(err);
            }
        }
        .header("Accept", "application/json");

        // Attach x-fapi-interaction-id for every request (required by backend/FAPI)
        req = req.header("x-fapi-interaction-id", &x_fapi);

        // Attach Authorization header if present
        let req = if let Some(auth) = Self::auth_header() {
            req.header("Authorization", &auth)
        } else {
            req
        };

        // Also attach a header with the union of scopes and roles from the access token.
        // This can be used by proxies/middleware for debugging or future enforcement.
        let req = if let Some(scopes_union) = Self::requested_scopes_header_value() {
            log!(format!(
                "[api_client] x-requested-scopes='{}'",
                scopes_union
            ));
            req.header("x-requested-scopes", &scopes_union)
        } else {
            log!("[api_client] x-requested-scopes: (none)");
            req
        };

        // Attach body for POST/PUT when provided
        let resp = match (method, body) {
            ("POST" | "PUT", Some(b)) => {
                req.json(b)
                    .map_err(|e| ApiError {
                        status: 0,
                        code: "SERIALIZE_ERROR".into(),
                        message: e.to_string(),
                    })?
                    .send()
                    .await
            }
            _ => req.send().await,
        }
        .map_err(|e| ApiError {
            status: 0,
            code: "NETWORK_ERROR".into(),
            message: e.to_string(),
        })?;

        let status = resp.status();
        let ok = resp.ok();

        if ok {
            log!(format!("[api_client] {} {} -> {}", method, url, status));
            let text = resp.text().await.unwrap_or_default();

            // Try to deserialize directly into the expected type first.
            match serde_json::from_str::<T>(&text) {
                Ok(parsed) => Ok(parsed),
                Err(e1) => {
                    // If the server wraps arrays in an object, try common envelope keys.
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                        let candidate = v
                            .get("accounts")
                            .or_else(|| v.get("data"))
                            .or_else(|| v.get("items"))
                            .or_else(|| v.get("results"))
                            .cloned();

                        if let Some(inner) = candidate {
                            match serde_json::from_value::<T>(inner) {
                                Ok(parsed) => return Ok(parsed),
                                Err(e2) => {
                                    return Err(ApiError {
                                        status,
                                        code: "DESERIALIZE_ERROR".into(),
                                        message: format!("{}; envelope parse failed: {}", e1, e2),
                                    });
                                }
                            }
                        }
                    }

                    Err(ApiError {
                        status,
                        code: "DESERIALIZE_ERROR".into(),
                        message: e1.to_string(),
                    })
                }
            }
        } else {
            let text = resp.text().await.unwrap_or_default();
            log!(format!(
                "[api_client] {} {} -> {} error body: {}",
                method, url, status, text
            ));

            if status == 401 {
                // Side-effects on unauthorized
                Self::handle_unauthorized_side_effects().await;
            }

            Err(Self::map_http_error(status, &text))
        }
    }

    pub async fn get<T: DeserializeOwned + 'static>(&self, path: &str) -> Result<T, ApiError> {
        self.send::<T, serde_json::Value>("GET", path, None).await
    }

    pub async fn post<T, B>(&self, path: &str, body: &B) -> Result<T, ApiError>
    where
        T: DeserializeOwned + 'static,
        B: Serialize + ?Sized,
    {
        self.send("POST", path, Some(body)).await
    }

    pub async fn put<T, B>(&self, path: &str, body: &B) -> Result<T, ApiError>
    where
        T: DeserializeOwned + 'static,
        B: Serialize + ?Sized,
    {
        self.send("PUT", path, Some(body)).await
    }

    /// DELETE typically returns no content; if your API returns JSON, add a variant returning T.
    pub async fn delete(&self, path: &str) -> Result<(), ApiError> {
        // Use unit type for successful response
        let _: serde_json::Value = self
            .send::<serde_json::Value, serde_json::Value>("DELETE", path, None)
            .await
            .unwrap_or(serde_json::json!(null));
        Ok(())
    }
}

#[cfg(any(test, debug_assertions))]
impl ApiClient {
    /// Expose for tests: compute Authorization header value based on session storage
    pub fn auth_header_value_for_test() -> Option<String> {
        Self::auth_header()
    }

    /// Expose for tests: error mapping preview
    pub fn map_error_preview(status: u16, body_text: &str) -> ApiError {
        Self::map_http_error(status, body_text)
    }

    /// Expose for tests: generate an interaction id (UUID v4)
    pub fn gen_interaction_id_for_test() -> String {
        Self::interaction_id()
    }
}
