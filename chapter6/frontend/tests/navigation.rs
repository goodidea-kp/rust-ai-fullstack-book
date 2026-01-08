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
async fn unauthenticated_nav_hidden() {
    let win = window().unwrap();
    let storage = win.session_storage().unwrap().unwrap();

    // Ensure no token present
    let _ = storage.remove_item("access_token");
    let _ = storage.remove_item("expires_at_ms");

    mount_app_at("/login").await;

    let doc = win.document().unwrap();

    // Navbar menu should not be active/visible for unauthenticated users
    let nav_menu = doc.query_selector(".navbar-menu.is-active").unwrap();
    assert!(
        nav_menu.is_none(),
        "navbar menu should be hidden when not authenticated"
    );

    let text = doc.body().unwrap().text_content().unwrap_or_default();
    assert!(
        !text.contains("Logout"),
        "Logout should not be visible when not authenticated"
    );
    assert!(
        !text.contains("Accounts"),
        "Accounts link should not be visible when not authenticated"
    );
}

#[wasm_bindgen_test(async)]
async fn authed_nav_visible_and_highlight() {
    let win = window().unwrap();
    let storage = win.session_storage().unwrap().unwrap();

    // Set a valid token with expiry 60s in the future
    storage.set_item("access_token", "test-token").unwrap();
    let future_exp_ms = (Date::now() as u64 + 60_000).to_string();
    storage.set_item("expires_at_ms", &future_exp_ms).unwrap();

    mount_app_at("/accounts").await;

    let doc = win.document().unwrap();

    // Navbar menu should be active/visible for authenticated users
    let nav_menu = doc.query_selector(".navbar-menu.is-active").unwrap();
    assert!(
        nav_menu.is_some(),
        "navbar menu should be visible when authenticated"
    );

    // Active nav item should be "Accounts"
    let active_item = doc.query_selector(".navbar-item.is-active").unwrap();
    let active_text = active_item
        .and_then(|el| el.text_content())
        .unwrap_or_default();

    assert!(
        active_text.contains("Accounts"),
        "Active nav item should be Accounts, got: {}",
        active_text
    );

    // Logout button visible
    let text = doc.body().unwrap().text_content().unwrap_or_default();
    assert!(
        text.contains("Logout"),
        "Logout should be visible when authenticated"
    );
}
