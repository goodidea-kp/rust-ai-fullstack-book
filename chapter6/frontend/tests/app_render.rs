use gloo_timers::future::TimeoutFuture;
use wasm_bindgen_test::*;
use web_sys::window;

wasm_bindgen_test_configure!(run_in_browser);

async fn mount_app() {
    let win = window().expect("window");
    let doc = win.document().expect("document");

    // Clean any prior root
    if let Some(existing) = doc.get_element_by_id("root") {
        existing.remove();
    }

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
async fn renders_hello_text() {
    mount_app().await;

    let doc = window().unwrap().document().unwrap();
    let root = doc.get_element_by_id("root").unwrap();
    let text = root.text_content().unwrap_or_default();
    assert!(
        text.contains("Dev InfoAPI_BASE_URL: /fdx/v6KEYCLOAK_URL: http://keycloak.local:8081KEYCLOAK_REALM: fdx-realmKEYCLOAK_CLIENT_ID: fdx-clientKEYCLOAK_REDIRECT_URI: http://localhost:8080/callbackKEYCLOAK_SCOPES: (no token)RUST Bank Account ManagerRUST Bank Account ManagerLoginAuthenticate with Keycloak to continue.Login with Keycloak"),
        "App should render 'RUST Bank Account Manager', got: {}",
        text
    );
}

#[wasm_bindgen_test(async)]
async fn dev_info_banner_in_debug_with_env_defaults() {
    // In tests, debug_assertions are enabled → dev banner renders.
    mount_app().await;

    let doc = window().unwrap().document().unwrap();
    let body_text = doc.body().unwrap().text_content().unwrap_or_default();

    // Check banner title
    assert!(
        body_text.contains("Dev Info"),
        "Dev banner should be present in debug builds, got: {}",
        body_text
    );

    // Check default compile-time envs surfaced in banner
    assert!(
        body_text.contains("API_BASE_URL: /fdx/v6"),
        "Expected default API_BASE_URL in banner"
    );
    assert!(
        body_text.contains("KEYCLOAK_URL: http://keycloak.local:8081"),
        "Expected default KEYCLOAK_URL in banner"
    );
    assert!(
        body_text.contains("KEYCLOAK_REALM: fdx-realm"),
        "Expected default KEYCLOAK_REALM in banner"
    );
    assert!(
        body_text.contains("KEYCLOAK_CLIENT_ID: fdx-client"),
        "Expected default KEYCLOAK_CLIENT_ID in banner"
    );
    assert!(
        body_text.contains("KEYCLOAK_REDIRECT_URI: http://localhost:8080/callback"),
        "Expected default KEYCLOAK_REDIRECT_URI in banner"
    );
}
