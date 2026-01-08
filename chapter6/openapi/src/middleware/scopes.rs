use axum::http::Request;
use axum::{
    body::Body,
    http::{Method, StatusCode},
    middleware::Next,
    response::Response,
};

use crate::middleware::auth::AuthUser;

// FDX scope constants
pub const SCOPE_ACCOUNT_BASIC: &str = "fdx:accountbasic:read";
pub const SCOPE_ACCOUNT_DETAILS: &str = "fdx:accountdetails:read";
pub const SCOPE_ACCOUNT_DETAILS_LEGACY: &str = "fdx:accountdetailed:read";

/// Middleware that enforces FDX scopes based on the request path/method.
///
/// Rules:
/// - GET /fdx/v6/accounts → require fdx:accountbasic:read
/// - GET /fdx/v6/accounts/{id} → require fdx:accountdetails:read (or legacy fdx:accountdetailed:read)
/// - OPTIONS requests are allowed (CORS preflight)
/// - Permission is granted if the required value is present in ANY of:
///     • JWT `scope` claim (space separated)
///     • JWT `scopes` claim (space separated)
///     • JWT `realm_access.roles`
///     • x-requested-scopes request header (space separated) — helpful for dev/proxy flows
pub async fn enforce_scopes_from_path(mut req: Request<Body>, next: Next) -> Response {
    // Allow preflight unconditionally
    if req.method() == Method::OPTIONS {
        return next.run(req).await;
    }

    let path = req.uri().path().to_string();
    let method = req.method().clone();

    // Parse optional x-requested-scopes header into a set for quick lookup
    let header_scopes: std::collections::HashSet<String> = req
        .headers()
        .get("x-requested-scopes")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split_whitespace().map(|t| t.to_string()).collect())
        .unwrap_or_default();

    // Helper: permission check against scope/scopes/roles/header.
    // If STRICT_SCOPE_AND_ROLE=true → require (scope|scopes|header) AND role.
    // Otherwise (default) → allow if any of the sources grants the permission.
    let has_permission = |user: &AuthUser, required: &str| -> bool {
        let in_scope = user
            .scope
            .as_deref()
            .map(|s| s.split_whitespace().any(|t| t == required))
            .unwrap_or(false);

        let in_scopes = user
            .scopes
            .as_deref()
            .map(|s| s.split_whitespace().any(|t| t == required))
            .unwrap_or(false);

        let in_roles = user.roles.iter().any(|r| r == required);
        let in_header = header_scopes.contains(required);

        let strict = std::env::var("STRICT_SCOPE_AND_ROLE")
            .map(|v| v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);

        if strict {
            (in_scope || in_scopes || in_header) && in_roles
        } else {
            in_scope || in_scopes || in_roles || in_header
        }
    };

    // Handle list route requiring fdx:accountbasic:read
    if method == Method::GET && (path == "/fdx/v6/accounts" || path == "/accounts") {
        let Some(user) = req.extensions().get::<AuthUser>() else {
            return forbidden("Missing authenticated user context");
        };
        if !has_permission(user, SCOPE_ACCOUNT_BASIC) {
            return forbidden("Insufficient permissions");
        }
    }

    // Handle detailed route: accept new and legacy scope names; union logic
    if method == Method::GET
        && (path.starts_with("/fdx/v6/accounts/") || path.starts_with("/accounts/"))
    {
        let Some(user) = req.extensions().get::<AuthUser>() else {
            return forbidden("Missing authenticated user context");
        };
        let permitted = has_permission(user, SCOPE_ACCOUNT_DETAILS)
            || has_permission(user, SCOPE_ACCOUNT_DETAILS_LEGACY);
        if !permitted {
            return forbidden("Insufficient permissions");
        }
    }

    next.run(req).await
}

fn forbidden(message: &str) -> Response {
    let body = serde_json::json!({
        "error": {
            "code": "FORBIDDEN",
            "message": message,
            "details": serde_json::Value::Null
        }
    });
    axum::response::Response::builder()
        .status(StatusCode::FORBIDDEN)
        .header(axum::http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&body).unwrap()))
        .unwrap()
}
