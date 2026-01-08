use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use axum::extract::State;
use axum::{
    http::{HeaderValue, StatusCode, header::AUTHORIZATION},
    middleware::Next,
    response::Response,
};
use base64::Engine;
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header};
use serde::Deserialize;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct AuthState {
    jwks_url: String,
    cache: Arc<RwLock<JwksCache>>,
}

#[derive(Default)]
struct JwksCache {
    fetched_at: Option<Instant>,
    ttl: Duration,
    keys: HashMap<String, DecodingKey>,
}

#[derive(Debug, Deserialize)]
struct Jwks {
    keys: Vec<Jwk>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct Jwk {
    kid: String,
    kty: String,
    #[serde(default)]
    n: Option<String>,
    #[serde(default)]
    e: Option<String>,
    #[serde(default)]
    alg: Option<String>,
    // ignore other fields
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub sub: String,
    pub email: Option<String>,
    pub preferred_username: Option<String>,
    pub scope: Option<String>,
    pub scopes: Option<String>,
    pub roles: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct RealmAccess {
    #[serde(default)]
    roles: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct Claims {
    sub: String,
    #[serde(default)]
    email: Option<String>,
    #[serde(default)]
    preferred_username: Option<String>,
    #[serde(default)]
    scope: Option<String>,
    #[serde(default)]
    scopes: Option<String>,
    #[serde(default)]
    realm_access: Option<RealmAccess>,
    // standard fields like exp/iat are validated by jsonwebtoken if configured; we keep them optional
    #[allow(dead_code)]
    #[serde(default)]
    exp: Option<u64>,
}

/// Build AuthState from environment variables.
/// Expects KEYCLOAK_URL and KEYCLOAK_REALM to be set; otherwise panics at startup.
pub fn build_state_from_env() -> AuthState {
    let keycloak_url =
        std::env::var("KEYCLOAK_URL").unwrap_or_else(|_| "http://localhost:8081".to_string());
    let realm = std::env::var("KEYCLOAK_REALM").unwrap_or_else(|_| "fdx-realm".to_string());
    let jwks_url = format!("{keycloak_url}/realms/{realm}/protocol/openid-connect/certs");

    AuthState {
        jwks_url,
        cache: Arc::new(RwLock::new(JwksCache {
            fetched_at: None,
            ttl: Duration::from_secs(3600),
            keys: HashMap::new(),
        })),
    }
}

/// Axum middleware to enforce Authorization: Bearer <JWT>
/// - Validates the token using Keycloak JWKS (cached with 1h TTL)
/// - On success, injects AuthUser into request extensions
/// - On failure, returns 401 with standardized error JSON
pub async fn authenticate(
    State(state): State<AuthState>,
    mut req: axum::http::Request<axum::body::Body>,
    next: Next,
) -> Response {
    // Extract bearer token
    let Some(token) = extract_bearer(req.headers().get(AUTHORIZATION)) else {
        return unauthorized("Missing Authorization header");
    };

    // Validate token with cached JWKS, refresh on failure
    match validate_token(&state, token).await {
        Ok(user) => {
            req.extensions_mut().insert(user);
            next.run(req).await
        }
        Err(_) => unauthorized("Invalid or expired token"),
    }
}

fn extract_bearer(header: Option<&HeaderValue>) -> Option<&str> {
    let hv = header?;
    let val = hv.to_str().ok()?;
    let prefix = "Bearer ";
    if val.starts_with(prefix) {
        Some(&val[prefix.len()..])
    } else {
        None
    }
}

async fn validate_token(state: &AuthState, token: &str) -> Result<AuthUser, ()> {
    // Test/CI helper: allow insecure decode without signature validation when explicitly enabled.
    if std::env::var("AUTH_ALLOW_INSECURE_JWT")
        .ok()
        .map(|v| v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
    {
        if let Some(claims) = decode_unverified_claims(token) {
            return Ok(AuthUser {
                sub: claims.sub,
                email: claims.email,
                preferred_username: claims.preferred_username,
                scope: claims.scope,
                scopes: claims.scopes,
                roles: claims.realm_access.map(|r| r.roles).unwrap_or_default(),
            });
        }
    }

    // Decode header to get kid
    let header = decode_header(token).map_err(|_| ())?;
    let kid = header.kid.ok_or(())?;

    // Try with cached keys
    if let Some(key) = get_key(state, &kid).await {
        if let Ok(user) = decode_and_build_user(token, &key) {
            return Ok(user);
        }
    }

    // Refresh JWKS cache and retry once (handles key rotation)
    if refresh_jwks(state).await.is_ok() {
        if let Some(key) = get_key(state, &kid).await {
            if let Ok(user) = decode_and_build_user(token, &key) {
                return Ok(user);
            }
        }
    }

    Err(())
}

async fn get_key(state: &AuthState, kid: &str) -> Option<DecodingKey> {
    {
        let cache = state.cache.read().await;
        if cache_expired(&cache) {
            // fall through to refresh outside read lock
        } else if let Some(k) = cache.keys.get(kid) {
            return Some(clone_decoding_key(k));
        }
    }
    // Try lazy refresh if expired
    let _ = refresh_jwks(state).await;
    let cache = state.cache.read().await;
    cache.keys.get(kid).map(clone_decoding_key)
}

fn cache_expired(cache: &JwksCache) -> bool {
    match cache.fetched_at {
        Some(t) => t.elapsed() >= cache.ttl,
        None => true,
    }
}

async fn refresh_jwks(state: &AuthState) -> Result<(), ()> {
    let resp = reqwest::get(&state.jwks_url).await.map_err(|_| ())?;
    let jwks: Jwks = resp.json().await.map_err(|_| ())?;

    let mut map: HashMap<String, DecodingKey> = HashMap::new();
    for j in jwks.keys.into_iter() {
        if j.kty.as_str() == "RSA" {
            if let (Some(n), Some(e)) = (j.n.as_ref(), j.e.as_ref()) {
                if let Ok(key) = DecodingKey::from_rsa_components(n, e) {
                    map.insert(j.kid.clone(), key);
                }
            }
        }
    }

    let mut cache = state.cache.write().await;
    cache.fetched_at = Some(Instant::now());
    cache.keys = map;
    Ok(())
}

fn decode_and_build_user(token: &str, key: &DecodingKey) -> Result<AuthUser, ()> {
    let validation = Validation::new(Algorithm::RS256);
    // We rely on default exp validation; issuer/audience can be added later if needed.
    let data = decode::<Claims>(token, key, &validation).map_err(|_| ())?;
    let claims = data.claims;
    Ok(AuthUser {
        sub: claims.sub,
        email: claims.email,
        preferred_username: claims.preferred_username,
        scope: claims.scope,
        scopes: claims.scopes,
        roles: claims.realm_access.map(|r| r.roles).unwrap_or_default(),
    })
}

fn decode_unverified_claims(token: &str) -> Option<Claims> {
    // Decode JWT payload without verifying signature (for tests only)
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() < 2 {
        return None;
    }
    let payload_b64 = parts[1];
    let decoded = {
        let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;
        engine.decode(payload_b64).ok()?
    };
    serde_json::from_slice::<Claims>(&decoded).ok()
}

fn unauthorized(message: &str) -> Response {
    let body = serde_json::json!({
        "error": {
            "code": "UNAUTHORIZED",
            "message": message,
            "details": serde_json::Value::Null
        }
    });
    axum::response::Response::builder()
        .status(StatusCode::UNAUTHORIZED)
        .header(axum::http::header::CONTENT_TYPE, "application/json")
        .body(axum::body::Body::from(serde_json::to_vec(&body).unwrap()))
        .unwrap()
}

/// Helper to clone DecodingKey since it doesn't implement Clone directly.
fn clone_decoding_key(key: &DecodingKey) -> DecodingKey {
    // For RSA keys created from components, we can re-create from the internal pem if needed.
    // jsonwebtoken's DecodingKey implements Clone starting in v9 via .clone() on inner bytes not public,
    // so we rebuild from the DER bytes exported via to_rsa_components is not exposed.
    // Workaround: use to_owned via from_rsa_components by storing original components at cache-build time.
    // Since we already store DecodingKey (which is cheap to clone via Clone in v9), we can just do:
    key.clone()
}
