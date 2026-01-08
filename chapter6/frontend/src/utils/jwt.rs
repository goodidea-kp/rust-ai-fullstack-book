use serde_json::Value;

/// Decode a base64 URL-safe string without requiring padding (JWT uses unpadded base64url).
pub fn base64_url_decode(input: &str) -> Option<Vec<u8>> {
    use base64::Engine;
    let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;
    engine.decode(input).ok()
}

/// Decode JWT payload (claims) from a compact token into serde_json::Value.
pub fn decode_claims_json(token: &str) -> Option<Value> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() < 2 {
        return None;
    }
    let payload_b64 = parts[1];
    let decoded = base64_url_decode(payload_b64)?;
    serde_json::from_slice(&decoded).ok()
}

/// Extract scopes (from "scope" string and "scopes" array) and roles (from "realm_access.roles").
pub fn extract_scopes_and_roles_from_token(token: &str) -> (Vec<String>, Vec<String>) {
    let mut scopes: Vec<String> = Vec::new();
    let mut roles: Vec<String> = Vec::new();

    if let Some(val) = decode_claims_json(token) {
        if let Some(scope_str) = val.get("scope").and_then(|v| v.as_str()) {
            scopes.extend(scope_str.split_whitespace().map(|s| s.to_string()));
        }
        if let Some(arr) = val.get("scopes").and_then(|v| v.as_array()) {
            for item in arr {
                if let Some(s) = item.as_str() {
                    scopes.push(s.to_string());
                }
            }
        }
        if let Some(realm_access) = val.get("realm_access") {
            if let Some(arr) = realm_access.get("roles").and_then(|v| v.as_array()) {
                for item in arr {
                    if let Some(s) = item.as_str() {
                        roles.push(s.to_string());
                    }
                }
            }
        }
    }

    (scopes, roles)
}

/// Treat permissions as the union of scopes and roles.
pub fn available_permissions_from_token(token: &str) -> Vec<String> {
    let (scopes, roles) = extract_scopes_and_roles_from_token(token);
    let mut set: std::collections::BTreeSet<String> = scopes.into_iter().collect();
    for r in roles {
        set.insert(r);
    }
    set.into_iter().collect()
}
