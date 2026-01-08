use gloo_timers::callback::Interval;
use yew::prelude::*;
use yew_router::prelude::*;

// Allow referencing this crate by its library name in shared modules (works in bin and lib).
extern crate self as frontend_wasm;
use frontend_wasm::utils::storage::KEY_ACCESS_TOKEN;

const DYNAMIC_SCOPES_POLL_MS: u32 = 500;

mod components {
    pub mod app_shell;
    pub mod callback_page;
    pub mod login_page;
    pub mod profile_modal;
    pub mod protected_route;
}
pub mod context;
pub mod pages;
pub mod services;
pub mod utils;

#[derive(Routable, Clone, PartialEq, Debug)]
pub enum Route {
    #[at("/")]
    Home,
    #[at("/login")]
    Login,
    #[at("/callback")]
    Callback,
    #[at("/accounts")]
    Accounts,
    #[at("/accounts/:id")]
    AccountDetail { id: String },
    #[not_found]
    #[at("/404")]
    NotFound,
}

fn switch(route: Route) -> Html {
    match route {
        Route::Home | Route::Login => html! { <components::login_page::LoginPage /> },
        Route::Callback => html! { <components::callback_page::CallbackPage /> },
        Route::Accounts => html! {
            <components::protected_route::ProtectedRoute>
                <pages::accounts_page::AccountsPage />
            </components::protected_route::ProtectedRoute>
        },
        Route::AccountDetail { id: _ } => html! {
            <components::protected_route::ProtectedRoute>
                <pages::account_detail_page::AccountDetailPage />
            </components::protected_route::ProtectedRoute>
        },
        Route::NotFound => {
            html! { <ybc::Section><ybc::Container><h1 class="title">{ "404 Not Found" }</h1></ybc::Container></ybc::Section> }
        }
    }
}

#[component(App)]
pub fn app() -> Html {
    let api = option_env!("API_BASE_URL").unwrap_or("/fdx/v6");
    let kc_url = option_env!("KEYCLOAK_URL").unwrap_or("http://keycloak.local:8081");
    let realm = option_env!("KEYCLOAK_REALM").unwrap_or("fdx-realm");
    let client_id = option_env!("KEYCLOAK_CLIENT_ID").unwrap_or("fdx-client");
    let redirect_uri =
        option_env!("KEYCLOAK_REDIRECT_URI").unwrap_or("http://localhost:8080/callback");
    let _scopes = option_env!("KEYCLOAK_SCOPES").unwrap_or("openid fdx:accountbasic:read");

    // Derive dynamic scopes at runtime (union of "scope"/"scopes" claims and realm_access.roles)
    // Make it reactive: keep in state and update periodically so it changes after login/logout without a full refresh.
    let dynamic_scopes = {
        let compute_dynamic_scopes = || -> String {
            let token = web_sys::window()
                .and_then(|w| w.session_storage().ok().flatten())
                .and_then(|s| s.get_item(KEY_ACCESS_TOKEN).ok().flatten())
                .map(|raw| raw.trim_matches('"').to_string());

            let mut dyn_scopes: Option<String> = None;

            if let Some(token) = token {
                let parts: Vec<&str> = token.split('.').collect();
                if parts.len() >= 2 {
                    use base64::Engine;
                    let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;
                    if let Ok(decoded) = engine.decode(parts[1]) {
                        if let Ok(payload) = serde_json::from_slice::<serde_json::Value>(&decoded) {
                            let mut set: std::collections::BTreeSet<String> =
                                std::collections::BTreeSet::new();
                            if let Some(scope_str) = payload.get("scope").and_then(|v| v.as_str()) {
                                for s in scope_str.split_whitespace() {
                                    if !s.is_empty() {
                                        set.insert(s.to_string());
                                    }
                                }
                            }
                            if let Some(arr) = payload.get("scopes").and_then(|v| v.as_array()) {
                                for v in arr {
                                    if let Some(s) = v.as_str() {
                                        if !s.is_empty() {
                                            set.insert(s.to_string());
                                        }
                                    }
                                }
                            }
                            if let Some(roles) = payload
                                .get("realm_access")
                                .and_then(|r| r.get("roles"))
                                .and_then(|v| v.as_array())
                            {
                                for r in roles {
                                    if let Some(s) = r.as_str() {
                                        if !s.is_empty() {
                                            set.insert(s.to_string());
                                        }
                                    }
                                }
                            }
                            if !set.is_empty() {
                                dyn_scopes = Some(set.into_iter().collect::<Vec<_>>().join(" "));
                            }
                        }
                    }
                }
            }
            dyn_scopes.unwrap_or("(no token)".to_string())
        };

        let state = use_state(compute_dynamic_scopes);

        {
            let state = state.clone();
            use_effect_with((), move |_| {
                let interval = Interval::new(DYNAMIC_SCOPES_POLL_MS, {
                    let state = state.clone();
                    move || {
                        let current = compute_dynamic_scopes();
                        if *state != current {
                            state.set(current);
                        }
                    }
                });
                move || drop(interval)
            });
        }

        state
    };

    html! {
        <BrowserRouter>
            { if cfg!(debug_assertions) {
                html! {
                    <ybc::Section>
                        <ybc::Container>
                            <article class="message is-info">
                                <div class="message-header"><p>{ "Dev Info" }</p></div>
                                <div class="message-body">
                                    <ul>
                                        <li>{ format!("API_BASE_URL: {}", api) }</li>
                                        <li>{ format!("KEYCLOAK_URL: {}", kc_url) }</li>
                                        <li>{ format!("KEYCLOAK_REALM: {}", realm) }</li>
                                        <li>{ format!("KEYCLOAK_CLIENT_ID: {}", client_id) }</li>
                                        <li>{ format!("KEYCLOAK_REDIRECT_URI: {}", redirect_uri) }</li>
                                        <li>{ format!("KEYCLOAK_SCOPES: {}", (*dynamic_scopes).clone()) }</li>
                                    </ul>
                                </div>
                            </article>
                        </ybc::Container>
                    </ybc::Section>
                }
            } else {
                html! {}
            }}
            <context::user_context::UserContextProvider>
                <components::app_shell::AppShell>
                    <Switch<Route> render={switch} />
                </components::app_shell::AppShell>
            </context::user_context::UserContextProvider>
        </BrowserRouter>
    }
}

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    // In headless wasm-bindgen-test pages, the bulma-calendar plugin JS is not loaded.
    // ybc injects a snippet that expects a global `bulmaCalendar`. Provide a no-op stub to avoid JS errors.
    {
        use wasm_bindgen::JsValue;
        let should_stub = js_sys::eval(
            "typeof window !== 'undefined' && typeof window.bulmaCalendar === 'undefined'",
        )
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
        if should_stub {
            let global = js_sys::global();
            let stub = js_sys::Object::new();
            // Return an array with a single object that has a no-op `on` function,
            // and a `value()` method (function), which ybc's inline snippet may call.
            let attach = js_sys::Function::new_no_args(
                "return [ { on: function(){}, value: function(){ return ''; } } ];",
            );
            let _ = js_sys::Reflect::set(&stub, &JsValue::from_str("attach"), attach.as_ref());

            // Provide a minimal calendarInstances with a get() that returns an object
            // exposing value() to satisfy snippet calls like `bulmaCalendar.calendarInstances.get(...).value()`.
            let instances = js_sys::Object::new();
            let get_fn =
                js_sys::Function::new_no_args("return { value: function(){ return ''; } };");
            let _ = js_sys::Reflect::set(&instances, &JsValue::from_str("get"), get_fn.as_ref());
            let _ =
                js_sys::Reflect::set(&stub, &JsValue::from_str("calendarInstances"), &instances);

            let _ = js_sys::Reflect::set(&global, &JsValue::from_str("bulmaCalendar"), &stub);
        }
    }

    let window = web_sys::window().expect("no global window");
    let document = window.document().expect("no document");

    // Ensure a Content Security Policy is present via meta tag (useful in dev where headers can't be set).
    // This addresses scanners flagging "CSP Header Not Set" by providing an equivalent policy in the document.
    // The policy allows:
    // - scripts/styles from self and jsdelivr (for bulma-accordion), permits 'unsafe-eval' due to Function::new_no_args stub usage
    // - inline styles used by some components
    // - images and fonts from self, data:, and https:
    // - API/WebSocket connections to self and localhost:3000 (dev proxy/backend)
    // Adjust as needed for your deployment.
    if document
        .query_selector(r#"meta[http-equiv="Content-Security-Policy"]"#)
        .ok()
        .flatten()
        .is_none()
    {
        if let Some(head) = document.head() {
            if let Ok(meta) = document.create_element("meta") {
                let _ = meta.set_attribute("http-equiv", "Content-Security-Policy");
                let policy = format!(
                    "default-src 'self'; \
script-src 'self' https://cdn.jsdelivr.net 'unsafe-eval'; \
style-src 'self' https://cdn.jsdelivr.net 'unsafe-inline'; \
img-src 'self' data: https:; \
font-src 'self' https://cdn.jsdelivr.net data:; \
connect-src 'self' {} {} ws: wss:; \
frame-ancestors 'none'; \
base-uri 'self'; \
object-src 'none'",
                    option_env!("API_BASE_URL").unwrap_or("http://localhost:3000"),
                    option_env!("KEYCLOAK_URL").unwrap_or("http://keycloak.local:8081")
                );
                let _ = meta.set_attribute("content", &*policy);
                let _ = head.append_child(&meta);
            }
        }
    }

    // Basic anti-clickjacking frame-busting as a fallback when headers aren't available.
    // If embedded in a cross-origin frame, hide the document to prevent UI interaction.
    {
        let framed = js_sys::eval("window.top !== window.self")
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if framed {
            let _ = js_sys::eval(
                "try { \
                    if (window.top && window.top.location.origin === window.location.origin) { \
                        window.top.location = window.location; \
                    } else { \
                        if (document && document.documentElement) { \
                            document.documentElement.style.display = 'none'; \
                        } \
                    } \
                } catch (e) { \
                    if (document && document.documentElement) { \
                        document.documentElement.style.display = 'none'; \
                    } \
                }",
            );
        }
    }

    // Apply persisted theme (light/dark) at startup on <html data-theme="...">
    {
        let theme = window
            .local_storage()
            .ok()
            .flatten()
            .and_then(|s| s.get_item("theme").ok().flatten())
            .map(|v| v.trim_matches('"').to_string())
            .unwrap_or_else(|| "light".to_string());
        let theme = if theme == "dark" { "dark" } else { "light" };
        if let Some(doc_el) = document.document_element() {
            let _ = doc_el.set_attribute("data-theme", &theme);
        }
    }

    // Ensure our app stylesheet is loaded (in case index.html doesn't include it)
    if document
        .query_selector(r#"link[href="assets/app.css"]"#)
        .ok()
        .flatten()
        .is_none()
    {
        if let Some(head) = document.head() {
            if let Ok(link) = document.create_element("link") {
                let _ = link.set_attribute("rel", "stylesheet");
                let _ = link.set_attribute("href", "assets/app.css");
                let _ = head.append_child(&link);
            }
        }
    }
    // Ensure bulma-accordion CSS/JS are loaded for <ybc::Accordions>
    if document
        .query_selector(r#"link[href*="bulma-accordion"]"#)
        .ok()
        .flatten()
        .is_none()
    {
        if let Some(head) = document.head() {
            if let Ok(link) = document.create_element("link") {
                let _ = link.set_attribute("rel", "stylesheet");
                let _ = link.set_attribute("href", "https://cdn.jsdelivr.net/npm/bulma-accordion@2.0.1/dist/css/bulma-accordion.min.css");
                let _ = head.append_child(&link);
            }
        }
    }
    if document
        .query_selector(r#"script[src*="bulma-accordion"]"#)
        .ok()
        .flatten()
        .is_none()
    {
        if let Some(head) = document.head() {
            if let Ok(script) = document.create_element("script") {
                let _ = script.set_attribute("src", "https://cdn.jsdelivr.net/npm/bulma-accordion@2.0.1/dist/js/bulma-accordion.min.js");
                let _ = script.set_attribute("defer", "defer");
                let _ = head.append_child(&script);
            }
        }
    }
    // Attempt to attach accordions if the plugin is available (no-op otherwise)
    let _ = js_sys::eval(
        "if (typeof window !== 'undefined' && window.bulmaAccordion && typeof window.bulmaAccordion.attach === 'function') { window.bulmaAccordion.attach(); }",
    );

    let root = document
        .get_element_by_id("root")
        .unwrap_or_else(|| document.body().expect("no body").into());
    yew::Renderer::<App>::with_root(root).render();
}
