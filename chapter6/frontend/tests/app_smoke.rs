use gloo_timers::future::TimeoutFuture;
use wasm_bindgen_test::*;
use web_sys::window;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test(async)]
async fn app_mounts_and_has_root() {
    let win = window().expect("window");
    let doc = win.document().expect("document");

    // Ensure a clean slate between tests
    if let Some(existing) = doc.get_element_by_id("root") {
        existing.remove();
    }

    // Create a root node in the test DOM
    let root = doc.create_element("div").unwrap();
    root.set_id("root");
    doc.body().unwrap().append_child(&root).unwrap();

    // Call start() which mounts the Yew app into #root
    frontend_wasm::start();

    // Give Yew a microtask to render into #root
    TimeoutFuture::new(0).await;

    // Assert that #root exists and has at least one child after mounting
    let root_after = doc.get_element_by_id("root").expect("#root should exist");
    assert!(root_after.has_child_nodes(), "App should render into #root");
}
