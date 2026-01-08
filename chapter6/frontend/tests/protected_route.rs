use gloo_timers::future::TimeoutFuture;
use js_sys::Date;
use wasm_bindgen_test::*;
use web_sys::window;

wasm_bindgen_test_configure!(run_in_browser);

async fn mount_app_at(path: &str) {
    let win = window().expect("window");
    let doc = win.document().expect("document");

    // Clean any prior root
    if let Some(existing) = doc.get_element_by_id("root") {
        existing.remove();
    }

    // Set the URL path before mounting the app so yew-router sees it
    let history = win.history().expect("history");
    history
        .replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(path))
        .ok();

    // Create a fresh root
    let root = doc.create_element("div").unwrap();
    root.set_id("root");
    doc.body().unwrap().append_child(&root).unwrap();

    // Mount the app
    frontend_wasm::start();

    // Allow render to occur
    TimeoutFuture::new(0).await;
}

#[wasm_bindgen_test(async)]
async fn protected_allows_when_token_valid() {
    let win = window().unwrap();
    let storage = win.session_storage().unwrap().unwrap();

    // Set a valid token with expiry 60s in the future
    storage.set_item("access_token", "test-token").unwrap();
    let future_exp_ms = (Date::now() as u64 + 60_000).to_string();
    storage.set_item("expires_at_ms", &future_exp_ms).unwrap();

    mount_app_at("/accounts").await;

    let doc = win.document().unwrap();
    let body_text = doc.body().unwrap().text_content().unwrap_or_default();
    assert!(
        body_text.contains("Accounts"),
        "Expected protected content to render when token is valid, got: {}",
        body_text
    );
}

#[wasm_bindgen_test(async)]
async fn protected_redirects_when_missing() {
    let win = window().unwrap();
    let storage = win.session_storage().unwrap().unwrap();

    // Clear token
    let _ = storage.remove_item("access_token");
    let _ = storage.remove_item("expires_at_ms");

    mount_app_at("/accounts").await;

    let doc = win.document().unwrap();
    let body_text = doc.body().unwrap().text_content().unwrap_or_default();

    assert!(
        body_text.contains("Redirecting to login"),
        "Expected redirect message when token missing, got: {}",
        body_text
    );
}
