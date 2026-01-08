use gloo_timers::callback::Timeout;
use js_sys::Date;
use yew::prelude::*;
use yew_router::prelude::use_navigator;

use crate::Route;

#[derive(Properties, PartialEq)]
pub struct ProtectedRouteProps {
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
        .get_item("access_token")
        .ok()
        .flatten()
        .map(|s| !s.trim_matches('"').is_empty())
        .unwrap_or(false);

    if !token_present {
        return false;
    }

    if let Some(exp_str) = storage.get_item("expires_at_ms").ok().flatten() {
        if let Ok(exp) = exp_str.trim_matches('"').parse::<u64>() {
            let now = Date::now() as u64;
            // consider token invalid if it's about to expire within skew
            return now + skew_ms < exp;
        }
    }
    false
}

#[component(ProtectedRoute)]
pub fn protected_route(props: &ProtectedRouteProps) -> Html {
    let nav = use_navigator().unwrap();
    let allowed = use_state(|| false);

    {
        let nav = nav.clone();
        let allowed = allowed.clone();
        use_effect_with((), move |_| {
            // 30s skew
            let valid = is_session_token_valid(30_000);
            if valid {
                allowed.set(true);
            } else {
                // Show message first, then redirect shortly so tests can observe status
                let nav2 = nav.clone();
                let timeout = Timeout::new(100, move || {
                    nav2.push(&Route::Login);
                });
                timeout.forget();
            }
            || ()
        });
    }

    if *allowed {
        html! {
            <ybc::Section>
                <ybc::Container>
                    { for props.children.iter() }
                </ybc::Container>
            </ybc::Section>
        }
    } else {
        html! {
            <ybc::Section>
                <ybc::Container>
                    <div role="status" aria-live="polite">
                        <ybc::Message classes={classes!("is-warning")}>
                            <ybc::MessageHeader>{ "Redirecting to login..." }</ybc::MessageHeader>
                            <ybc::MessageBody>
                                { "Your session is missing or expired. You will be redirected shortly." }
                            </ybc::MessageBody>
                        </ybc::Message>
                    </div>
                </ybc::Container>
            </ybc::Section>
        }
    }
}
