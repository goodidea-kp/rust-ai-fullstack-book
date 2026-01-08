/*!
Utilities for interacting with the clipboard from the browser.

We prefer the modern Clipboard API when available. To avoid requiring extra
web-sys feature flags (like Document::execCommand), we invoke
navigator.clipboard.writeText via JS reflection. We consider the copy
successful if the method exists and is invoked without a JS exception.
*/

use js_sys::Reflect;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;

/// Copy the given text to the user's clipboard. Returns true on best-effort success.
pub fn copy(text: &str) -> bool {
    // Ensure we're in a browser environment
    if web_sys::window().is_some() {
        // Access navigator via the global object to avoid extra web-sys feature gates.
        let global = js_sys::global();

        // navigator.clipboard.writeText(text) via reflection
        if let Ok(navigator) = Reflect::get(&global, &JsValue::from_str("navigator")) {
            if let Ok(clipboard) = Reflect::get(&navigator, &JsValue::from_str("clipboard")) {
                if let Ok(write_text) = Reflect::get(&clipboard, &JsValue::from_str("writeText")) {
                    if let Ok(func) = write_text.dyn_into::<js_sys::Function>() {
                        // Call with `clipboard` as `this`
                        if func.call1(&clipboard, &JsValue::from_str(text)).is_ok() {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}
