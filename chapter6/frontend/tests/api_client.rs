use uuid::Uuid;
use wasm_bindgen_test::*;
use web_sys::window;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn base_url_defaults() {
    let client = frontend_wasm::services::api_client::ApiClient::new();
    assert_eq!(client.base_url(), "/fdx/v6");
}

#[wasm_bindgen_test(async)]
async fn auth_header_absent_and_present() {
    let win = window().unwrap();
    let storage = win.session_storage().unwrap().unwrap();

    // Clear token
    let _ = storage.remove_item("access_token");
    assert!(
        frontend_wasm::services::api_client::ApiClient::auth_header_value_for_test().is_none(),
        "Auth header should be None when no token"
    );

    // Set token
    storage.set_item("access_token", "abc123").unwrap();
    let hdr = frontend_wasm::services::api_client::ApiClient::auth_header_value_for_test();
    assert_eq!(hdr.as_deref(), Some("Bearer abc123"));
}

#[wasm_bindgen_test]
fn interaction_id_is_uuid_v4() {
    let id = frontend_wasm::services::api_client::ApiClient::gen_interaction_id_for_test();
    let parsed = Uuid::parse_str(&id).expect("valid uuid");
    assert_eq!(parsed.get_version_num(), 4);
}

#[wasm_bindgen_test]
fn maps_standard_error_envelope() {
    let body = r#"{"error":{"code":"FORBIDDEN","message":"You shall not pass","details":null}}"#;
    let err = frontend_wasm::services::api_client::ApiClient::map_error_preview(403, body);
    assert_eq!(err.status, 403);
    assert_eq!(err.code, "FORBIDDEN");
    assert_eq!(err.message, "You shall not pass");
}

#[wasm_bindgen_test]
fn maps_status_fallbacks() {
    let e401 = frontend_wasm::services::api_client::ApiClient::map_error_preview(401, "");
    assert_eq!(e401.code, "UNAUTHORIZED");

    let e403 = frontend_wasm::services::api_client::ApiClient::map_error_preview(403, "");
    assert_eq!(e403.message, "Insufficient permissions");

    let e404 = frontend_wasm::services::api_client::ApiClient::map_error_preview(404, "");
    assert_eq!(e404.message, "Resource not found");

    let e500 = frontend_wasm::services::api_client::ApiClient::map_error_preview(500, "");
    assert_eq!(e500.code, "INTERNAL_ERROR");
}
