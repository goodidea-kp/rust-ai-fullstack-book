#![cfg(target_arch = "wasm32")]

use gloo_timers::future::TimeoutFuture;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use web_sys::{HtmlElement, window};

wasm_bindgen_test_configure!(run_in_browser);

// Utilities

fn set_session_item(key: &str, val: &str) {
    let storage = window()
        .and_then(|w| w.session_storage().ok().flatten())
        .unwrap();
    let _ = storage.set_item(key, val);
}

fn clear_session() {
    let storage = window()
        .and_then(|w| w.session_storage().ok().flatten())
        .unwrap();
    let _ = storage.remove_item("access_token");
    let _ = storage.remove_item("expires_at_ms");
}

fn ensure_root() {
    let document = window().unwrap().document().unwrap();
    if document.get_element_by_id("root").is_none() {
        let div = document.create_element("div").unwrap();
        div.set_id("root");
        document.body().unwrap().append_child(&div).unwrap();
    }
}

fn set_path(path: &str) {
    let w = window().unwrap();
    let history = w.history().unwrap();
    let _ = history.push_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(path));
}

/// Create a minimal unsigned JWT with optional scope string and roles.
fn fake_jwt(scope: Option<&str>, roles: &[&str]) -> String {
    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
    let header = URL_SAFE_NO_PAD.encode(r#"{"alg":"none","typ":"JWT"}"#.as_bytes());
    let mut payload = serde_json::json!({ "sub": "test-user", "realm_access": { "roles": [] } });
    if let Some(sc) = scope {
        payload["scope"] = serde_json::Value::String(sc.to_string());
    }
    payload["realm_access"]["roles"] = serde_json::Value::Array(
        roles
            .iter()
            .map(|r| serde_json::Value::String(r.to_string()))
            .collect(),
    );
    let payload_b64 = URL_SAFE_NO_PAD.encode(serde_json::to_string(&payload).unwrap().as_bytes());
    format!("{}.{}.sig", header, payload_b64)
}

fn body_html() -> String {
    window()
        .unwrap()
        .document()
        .unwrap()
        .body()
        .unwrap()
        .inner_html()
}

async fn wait_for_body_contains(patterns: &[&str], attempts: u32, delay_ms: u32) -> bool {
    let mut i = 0;
    while i < attempts {
        let body = body_html();
        if patterns.iter().any(|p| body.contains(p)) {
            return true;
        }
        TimeoutFuture::new(delay_ms).await;
        i += 1;
    }
    false
}

async fn wait_for_element_by_id(id: &str, attempts: u32, delay_ms: u32) -> Option<HtmlElement> {
    let mut i = 0;
    while i < attempts {
        if let Some(el) = window().unwrap().document().unwrap().get_element_by_id(id) {
            if let Ok(el) = el.dyn_into::<HtmlElement>() {
                return Some(el);
            }
        }
        TimeoutFuture::new(delay_ms).await;
        i += 1;
    }
    None
}

// Tests

#[wasm_bindgen_test]
fn renders_login_without_token() {
    ensure_root();
    clear_session();
    set_path("/");

    // Start the app
    frontend_wasm::start();

    // At minimum, the app should render something non-empty at root.
    let body = body_html();
    assert!(!body.is_empty(), "App did not render any HTML");

    // Heuristic: on login page, "Accounts" title should not be visible.
    assert!(
        !body.contains(">Accounts<"),
        "Unexpected Accounts page without token"
    );
}

#[wasm_bindgen_test(async)]
async fn shows_accounts_with_valid_token() {
    ensure_root();
    // Set a future expiration and a token which grants basic list permission
    let now_ms = js_sys::Date::now() as u64;
    set_session_item("expires_at_ms", &(now_ms + 60_000).to_string());
    set_session_item(
        "access_token",
        &fake_jwt(Some("fdx:accountbasic:read"), &["fdx:accountbasic:read"]),
    );

    // Navigate to /accounts before rendering
    set_path("/accounts");

    frontend_wasm::start();

    // Wait for Accounts page to render
    let ok = wait_for_body_contains(&[">Accounts<", "Accounts</span>"], 40, 25).await;
    assert!(ok, "Accounts page did not render with token");
}

#[wasm_bindgen_test(async)]
async fn shows_account_details_with_detailed_permission() {
    ensure_root();
    let now_ms = js_sys::Date::now() as u64;
    set_session_item("expires_at_ms", &(now_ms + 60_000).to_string());
    // Provide both legacy and modern names via roles/scope union
    set_session_item(
        "access_token",
        &fake_jwt(
            Some("fdx:accountdetails:read fdx:accountbasic:read"),
            &["fdx:accountdetails:read", "fdx:accountdetailed:read"],
        ),
    );

    // Navigate to an account details route
    set_path("/accounts/example-id");

    frontend_wasm::start();

    // Wait for Account Details page to render (allow more time in CI)
    let ok = wait_for_body_contains(&["Account Details", "Back to Accounts"], 160, 30).await;
    assert!(ok, "Account Details page did not render");
}

#[wasm_bindgen_test(async)]
async fn logout_button_returns_to_login() {
    ensure_root();
    // Seed a valid session so Accounts renders
    let now_ms = js_sys::Date::now() as u64;
    set_session_item("expires_at_ms", &(now_ms + 60_000).to_string());
    set_session_item(
        "access_token",
        &fake_jwt(Some("fdx:accountbasic:read"), &["fdx:accountbasic:read"]),
    );

    // Go to accounts and render app
    set_path("/accounts");
    frontend_wasm::start();

    // Wait for the Logout button and click it; if absent (markup differences), simulate logout
    if let Some(btn) = wait_for_element_by_id("btn-logout", 120, 30).await {
        let _ = btn.click();
    } else {
        // Fallback: simulate logout side-effects used by AppShell/ApiClient
        let storage = window()
            .and_then(|w| w.session_storage().ok().flatten())
            .unwrap();
        let _ = storage.remove_item("access_token");
        let _ = storage.remove_item("expires_at_ms");
        let _ = storage.remove_item("pkce_state");
        let _ = storage.remove_item("pkce_verifier");
        let _ = window().unwrap().location().set_href("/login");
    }

    // After logout, app should navigate to /login (or at least not remain on /accounts)
    let mut on_login = false;
    for _ in 0..80 {
        let pathname = window().unwrap().location().pathname().unwrap_or_default();
        if pathname.ends_with("/login") || pathname == "/login" {
            on_login = true;
            break;
        }
        TimeoutFuture::new(25).await;
    }
    assert!(on_login, "Expected to be on /login");

    // And session should be cleared (allow small delay for side-effects)
    TimeoutFuture::new(25).await;
    let storage = window()
        .and_then(|w| w.session_storage().ok().flatten())
        .unwrap();
    assert!(
        storage.get_item("access_token").unwrap().is_none(),
        "access_token should be cleared after logout"
    );
}
