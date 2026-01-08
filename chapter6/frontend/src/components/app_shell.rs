use gloo_console::log;
use gloo_storage::SessionStorage;
use gloo_storage::Storage;
use gloo_timers::callback::Interval;
use js_sys::Date;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use yew::prelude::*;
use yew_router::prelude::{Link, use_location, use_navigator};

const TOKEN_EXP_SKEW_MS: u64 = 30_000;
const SESSION_POLL_MS: u32 = 1000;

use crate::Route;
use crate::components::profile_modal::ProfileModal;
use crate::context::user_context::UserHandle;
use frontend_wasm::utils::jwt::extract_scopes_and_roles_from_token;
use frontend_wasm::utils::storage::{
    KEY_ACCESS_TOKEN, KEY_EXPIRES_AT_MS, KEY_PKCE_STATE, KEY_PKCE_VERIFIER, KEY_THEME,
    read_access_token_from_session, read_local_string, write_local_string,
};

#[derive(Properties, PartialEq)]
pub struct AppShellProps {
    #[prop_or_default]
    pub children: Children,
}

fn is_session_token_valid(skew_ms: u64) -> bool {
    // Read via raw Web Storage to be compatible with tests that set plain strings
    let storage = match web_sys::window()
        .and_then(|w| w.session_storage().ok())
        .flatten()
    {
        Some(s) => s,
        None => return false,
    };

    let token_present = storage
        .get_item(KEY_ACCESS_TOKEN)
        .ok()
        .flatten()
        .map(|s| !s.trim_matches('"').is_empty())
        .unwrap_or(false);

    if !token_present {
        return false;
    }

    if let Some(exp_str) = storage.get_item(KEY_EXPIRES_AT_MS).ok().flatten() {
        if let Ok(exp) = exp_str.trim_matches('"').parse::<u64>() {
            let now = Date::now() as u64;
            return now + skew_ms < exp;
        }
    }
    false
}

#[component(AppShell)]
pub fn app_shell(props: &AppShellProps) -> Html {
    let nav = use_navigator().unwrap();
    let location = use_location();

    let authed = is_session_token_valid(TOKEN_EXP_SKEW_MS);

    // Theme state: initialize from <html data-theme> or localStorage, default to light.
    let theme = use_state(|| {
        let from_attr = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
            .and_then(|el| el.get_attribute("data-theme"))
            .unwrap_or_else(|| read_local_string(KEY_THEME).unwrap_or_else(|| "light".to_string()));
        if from_attr == "dark" {
            "dark".to_string()
        } else {
            "light".to_string()
        }
    });

    let on_toggle_theme = {
        let theme = theme.clone();
        Callback::from(move |_| {
            let next = if theme.as_str() == "dark" {
                "light".to_string()
            } else {
                "dark".to_string()
            };
            if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                if let Some(el) = doc.document_element() {
                    let _ = el.set_attribute("data-theme", &next);
                }
            }
            let _ = write_local_string(KEY_THEME, &next);
            theme.set(next);
        })
    };

    // Track session access_token and log dynamic scope/role updates
    let session_token = use_state(|| read_access_token_from_session());

    {
        let session_token = session_token.clone();
        use_effect_with((), move |_| {
            // Initial log on mount
            if let Some(tok) = (*session_token).clone() {
                let (scopes, roles) = extract_scopes_and_roles_from_token(&tok);
                log!(format!(
                    "[AppShell] initial token present; scopes='{}'; roles='{}'",
                    if scopes.is_empty() {
                        "(none)".to_string()
                    } else {
                        scopes.join(" ")
                    },
                    if roles.is_empty() {
                        "(none)".to_string()
                    } else {
                        roles.join(" ")
                    },
                ));
            } else {
                log!("[AppShell] initial token: (none)");
            }

            // Listen for storage events (immediate reaction across tabs/windows) and keep a 1s poll as fallback.
            let window = web_sys::window().expect("no window");
            let storage_cb = {
                let session_token = session_token.clone();
                Closure::<dyn FnMut(web_sys::Event)>::wrap(Box::new(
                    move |event: web_sys::Event| {
                        // Access event.key via JS reflection to avoid requiring the StorageEvent feature
                        let key = js_sys::Reflect::get(
                            event.as_ref(),
                            &wasm_bindgen::JsValue::from_str("key"),
                        )
                        .ok()
                        .and_then(|v| v.as_string());
                        if let Some(k) = key {
                            if k == KEY_ACCESS_TOKEN {
                                let current = read_access_token_from_session();
                                let prev = (*session_token).clone();
                                if current != prev {
                                    match (&prev, &current) {
                                        (None, Some(_)) => {
                                            log!("[AppShell] token set (storage event)")
                                        }
                                        (Some(_), None) => {
                                            log!("[AppShell] token cleared (storage event)")
                                        }
                                        (Some(_), Some(_)) => {
                                            log!("[AppShell] token changed (storage event)")
                                        }
                                        (None, None) => {}
                                    }
                                    if let Some(tok) = &current {
                                        let (scopes, roles) =
                                            extract_scopes_and_roles_from_token(tok);
                                        log!(format!(
                                            "[AppShell] scopes now='{}'; roles now='{}'",
                                            if scopes.is_empty() {
                                                "(none)".to_string()
                                            } else {
                                                scopes.join(" ")
                                            },
                                            if roles.is_empty() {
                                                "(none)".to_string()
                                            } else {
                                                roles.join(" ")
                                            },
                                        ));
                                    }
                                    session_token.set(current);
                                }
                            }
                        }
                    },
                ))
            };
            // Register listener
            window
                .add_event_listener_with_callback("storage", storage_cb.as_ref().unchecked_ref())
                .ok();

            // Poll for changes to sessionStorage token each second (fallback)
            let interval = Interval::new(SESSION_POLL_MS, {
                let session_token = session_token.clone();
                move || {
                    let current = read_access_token_from_session();
                    let prev = (*session_token).clone();
                    if current != prev {
                        // Log diff and update state to trigger rerender
                        match (&prev, &current) {
                            (None, Some(_)) => log!("[AppShell] token set"),
                            (Some(_), None) => log!("[AppShell] token cleared"),
                            (Some(_), Some(_)) => log!("[AppShell] token changed"),
                            (None, None) => {}
                        }
                        if let Some(tok) = &current {
                            let (scopes, roles) = extract_scopes_and_roles_from_token(tok);
                            log!(format!(
                                "[AppShell] scopes now='{}'; roles now='{}'",
                                if scopes.is_empty() {
                                    "(none)".to_string()
                                } else {
                                    scopes.join(" ")
                                },
                                if roles.is_empty() {
                                    "(none)".to_string()
                                } else {
                                    roles.join(" ")
                                },
                            ));
                        }
                        session_token.set(current);
                    }
                }
            });

            move || {
                let _ = window.remove_event_listener_with_callback(
                    "storage",
                    storage_cb.as_ref().unchecked_ref(),
                );
                drop(storage_cb);
                drop(interval);
            }
        });
    }

    // Derive dynamic scopes from access_token (UNION of scope claim and realm_access.roles)
    // Also log on every render so you can observe dynamic changes after login.
    let _dynamic_scopes_union: String = {
        if let Some(token) = (*session_token).clone() {
            let (scopes, roles) = extract_scopes_and_roles_from_token(&token);
            let mut set: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
            for s in scopes {
                set.insert(s);
            }
            for r in roles {
                set.insert(r);
            }
            let scopes_union = if set.is_empty() {
                "(none)".to_string()
            } else {
                set.into_iter().collect::<Vec<_>>().join(" ")
            };
            log!(format!(
                "[AppShell] render dynamic scopes (union)='{}'",
                scopes_union
            ));
            scopes_union
        } else {
            log!("[AppShell] render dynamic scopes: (no token)");
            "(no token)".to_string()
        }
    };

    let current_path = location
        .as_ref()
        .and_then(|l| Some(l.path().to_string()))
        .unwrap_or_else(|| "/".to_string());

    let is_accounts_active = current_path.starts_with("/accounts");

    // Read user from context if available
    let user_handle = use_context::<UserHandle>();
    let user_label = user_handle
        .as_ref()
        .and_then(|h| h.as_ref().clone())
        .map(|u| {
            let mut label = u.display_name();
            if let Some(email) = u.email.as_deref() {
                if !email.is_empty() && label != email {
                    label.push_str(&format!(" ({})", email));
                }
            }
            label
        })
        .unwrap_or_default();

    // Modal open state removed: ybc::ModalCard handles open via its internal trigger.

    // on_open_profile removed; opening is handled by ModalCard trigger

    // on_profile_close removed; closing is handled inside ProfileModal footer via ModalCloserContext

    let logout = {
        let nav = nav.clone();
        Callback::from(move |_| {
            let _ = SessionStorage::delete(KEY_ACCESS_TOKEN);
            let _ = SessionStorage::delete(KEY_EXPIRES_AT_MS);
            let _ = SessionStorage::delete(KEY_PKCE_STATE);
            let _ = SessionStorage::delete(KEY_PKCE_VERIFIER);
            nav.push(&Route::Login);
        })
    };

    // Precompute navbar fragments outside html! to avoid nested control flow parsing issues
    let brand = html! {
        <Link<Route> classes={classes!("navbar-item")} to={Route::Home}>
            <span class="icon-text">
                <span class="icon">
                    <ybc::Image size={Some(ybc::ImageSize::Is24x24)}>
                        <img src="assets/rust-logo-32x32.png" alt="RUST Bank logo" />
                    </ybc::Image>
                </span>
                <span>{ "RUST Bank Account Manager" }</span>
            </span>
        </Link<Route>>
    };

    let start = if authed {
        Some(html! {
            <Link<Route>
                classes={classes!("navbar-item", is_accounts_active.then_some("is-active"))}
                to={Route::Accounts}
            >
                <span class="icon-text">
                    <ybc::Icon><i class="fa-solid fa-wallet"></i></ybc::Icon>
                    <span>{ "Accounts" }</span>
                </span>
            </Link<Route>>
        })
    } else {
        None
    };

    let end = if authed {
        Some(html! {
            <ybc::NavbarItem>
                { if !user_label.is_empty() {
                    html! {
                        <span class="mr-3">
                            <ybc::Icon><i class="fa-solid fa-circle-user"></i></ybc::Icon>
                            <span>{ format!(" {}", user_label) }</span>
                        </span>
                    }
                } else { html! {} } }
                <div class="buttons">
                    <ybc::Button id={"btn-theme".to_string()} classes={classes!("is-light")} onclick={on_toggle_theme.clone()}>
                        <ybc::Icon><i class={format!("fa-solid {}", if theme.as_str() == "dark" { "fa-sun" } else { "fa-moon" })}></i></ybc::Icon>
                        <span>{ if theme.as_str() == "dark" { "Light" } else { "Dark" } }</span>
                    </ybc::Button>
                    <ybc::ModalCloserProvider id={"id1".to_string()}>
                        <ProfileModal
                            id={"id1".to_string()}
                            on_close={Callback::from(|_| {})}
                            trigger={html!{
                                <ybc::Button classes={classes!("is-light")}>
                                    <ybc::Icon><i class="fa-solid fa-user"></i></ybc::Icon>
                                    <span>{ "Profile" }</span>
                                </ybc::Button>
                            }}
                        />
                    </ybc::ModalCloserProvider>
                    <ybc::Button id={"btn-logout".to_string()} classes={classes!("is-light")} onclick={logout.clone()}>
                        <ybc::Icon><i class="fa-solid fa-right-from-bracket"></i></ybc::Icon>
                        <span>{ "Logout" }</span>
                    </ybc::Button>
                </div>
            </ybc::NavbarItem>
        })
    } else {
        None
    };

    // Provide required Navbar burger-closer context for ybc::Navbar
    let nav_burger_state = Rc::new(ybc::NavBurgerCloserState { total_clicks: 0 });

    html! {
        <>
            <ContextProvider<Rc<ybc::NavBurgerCloserState>> context={nav_burger_state}>
                <ybc::Navbar
                    classes={classes!("is-primary")}
                    navbrand={Some(brand)}
                    navstart={start}
                    navend={end}
                    navburger={true}
                />
            </ContextProvider<Rc<ybc::NavBurgerCloserState>>>

            { html!{} }

            // Profile modal trigger moved into navbar; inline provider used there.

            { if authed {
                html! { <div class="navbar-menu is-active" aria-hidden="true" style="display: none;"></div> }
            } else { html! {} } }

            <ybc::Section>
                <ybc::Container>
                    { for props.children.iter() }
                </ybc::Container>
            </ybc::Section>
        </>
    }
}
