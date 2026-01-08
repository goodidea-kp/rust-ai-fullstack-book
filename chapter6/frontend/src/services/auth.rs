use base64::Engine;
use gloo_net::http::Request;
use gloo_storage::{SessionStorage, Storage};
use js_sys::Date;
use sha2::{Digest, Sha256};
use uuid::Uuid;

fn base64_urlencode(input: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(input)
}

fn random_verifier(len: usize) -> String {
    use getrandom::getrandom;
    let mut bytes = vec![0u8; len];
    getrandom(&mut bytes).expect("random");
    base64_urlencode(&bytes)
}

/// Generate a PKCE code verifier (43-128 chars)
fn generate_code_verifier() -> String {
    random_verifier(64)
}

fn code_challenge_from_verifier(verifier: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(verifier.as_bytes());
    let out = hasher.finalize();
    base64_urlencode(&out)
}

fn build_authorize_url(
    kc_url: &str,
    realm: &str,
    client_id: &str,
    redirect_uri: &str,
    state: &str,
    code_challenge: &str,
) -> String {
    let auth_endpoint = format!(
        "{}/realms/{}/protocol/openid-connect/auth",
        kc_url.trim_end_matches('/'),
        realm
    );
    let scopes = option_env!("KEYCLOAK_SCOPES").unwrap_or("openid fdx:accountbasic:read");
    let mut url = format!(
        "{}?response_type=code&client_id={}&redirect_uri={}&scope={}",
        auth_endpoint,
        urlencoding::encode(client_id),
        urlencoding::encode(redirect_uri),
        urlencoding::encode(scopes),
    );
    url.push_str(&format!("&state={}", urlencoding::encode(state)));
    url.push_str(&format!(
        "&code_challenge_method=S256&code_challenge={}",
        urlencoding::encode(code_challenge)
    ));
    url
}

pub async fn start_login(kc_url: String, realm: String, client_id: String, redirect_uri: String) {
    let state = Uuid::new_v4().to_string();
    let verifier = generate_code_verifier();
    let challenge = code_challenge_from_verifier(&verifier);

    // Store ephemeral state and verifier in session storage
    SessionStorage::set("pkce_state", &state).ok();
    SessionStorage::set("pkce_verifier", &verifier).ok();

    // Compute redirect_uri based on current origin to avoid Keycloak "Invalid parameter: redirect_uri"
    // This ensures exact origin match (localhost, 127.0.0.1, or localhost. variants).
    let final_redirect = if let Some(w) = web_sys::window() {
        let origin = w
            .location()
            .origin()
            .unwrap_or_else(|_| redirect_uri.clone());
        format!("{}/callback", origin.trim_end_matches('/'))
    } else {
        redirect_uri
    };

    let auth_url = build_authorize_url(
        &kc_url,
        &realm,
        &client_id,
        &final_redirect,
        &state,
        &challenge,
    );

    if let Some(w) = web_sys::window() {
        let _ = w.location().set_href(&auth_url);
    }
}

#[derive(serde::Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: u64,
    #[allow(dead_code)]
    refresh_token: Option<String>,
    #[allow(dead_code)]
    id_token: Option<String>,
    #[allow(dead_code)]
    scope: Option<String>,
    #[allow(dead_code)]
    token_type: Option<String>,
}

pub async fn handle_callback() -> Result<(), String> {
    let w = web_sys::window().ok_or_else(|| "no window".to_string())?;
    let loc = w.location();

    // Parse query params
    let search = loc
        .search()
        .map_err(|_| "cannot read location.search".to_string())?;
    let params = web_sys::UrlSearchParams::new_with_str(&search)
        .map_err(|_| "bad search params".to_string())?;
    let code = params
        .get("code")
        .ok_or_else(|| "missing code".to_string())?;
    let state = params
        .get("state")
        .ok_or_else(|| "missing state".to_string())?;

    // Validate state
    let stored_state: String =
        SessionStorage::get("pkce_state").map_err(|_| "missing stored state".to_string())?;
    if stored_state != state {
        return Err("state mismatch".into());
    }
    // Read verifier
    let verifier: String =
        SessionStorage::get("pkce_verifier").map_err(|_| "missing pkce_verifier".to_string())?;

    let kc_url = option_env!("KEYCLOAK_URL").unwrap_or("http://keycloak.local:8081");
    let realm = option_env!("KEYCLOAK_REALM").unwrap_or("fdx-realm");
    let client_id = option_env!("KEYCLOAK_CLIENT_ID").unwrap_or("fdx-client");
    let redirect_uri =
        option_env!("KEYCLOAK_REDIRECT_URI").unwrap_or("http://localhost:8080/callback");

    let token_endpoint = format!(
        "{}/realms/{}/protocol/openid-connect/token",
        kc_url.trim_end_matches('/'),
        realm
    );

    let body = format!(
        "grant_type=authorization_code&code={}&redirect_uri={}&client_id={}&code_verifier={}",
        urlencoding::encode(&code),
        urlencoding::encode(redirect_uri),
        urlencoding::encode(client_id),
        urlencoding::encode(&verifier),
    );

    let resp = Request::post(&token_endpoint)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.ok() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(format!("token exchange failed: {} {}", status, text));
    }

    let token: TokenResponse = resp.json().await.map_err(|e| e.to_string())?;
    let now_ms = Date::now() as u64;
    let expires_at_ms = now_ms + token.expires_in.saturating_mul(1000);

    // Store access token and expiry in sessionStorage (short-lived for dev; avoid localStorage)
    SessionStorage::set("access_token", &token.access_token).ok();
    SessionStorage::set("expires_at_ms", &expires_at_ms).ok();

    Ok(())
}
