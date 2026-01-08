use frontend_wasm::utils::jwt::decode_claims_json;
use frontend_wasm::utils::storage::{KEY_ACCESS_TOKEN, KEY_ID_TOKEN, read_session_string};
use yew::prelude::*;

/// Extract profile fields from id_token or access_token (fallback)
/// Returns (display_name, username, email, picture_url)
fn extract_profile_from_tokens() -> (String, String, String, Option<String>) {
    let token = read_session_string(KEY_ID_TOKEN).or_else(|| read_session_string(KEY_ACCESS_TOKEN));
    if let Some(t) = token {
        if let Some(claims) = decode_claims_json(&t) {
            let full_name = claims
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let username = claims
                .get("preferred_username")
                .and_then(|v| v.as_str())
                .or_else(|| claims.get("nickname").and_then(|v| v.as_str()))
                .unwrap_or("")
                .to_string();
            let email = claims
                .get("email")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let picture = claims
                .get("picture")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());

            let display_name = if !full_name.is_empty() {
                full_name.clone()
            } else if !username.is_empty() {
                username.clone()
            } else {
                "User".to_string()
            };

            return (display_name, username, email, picture);
        }
    }
    ("User".to_string(), "".to_string(), "".to_string(), None)
}

/// Build initials from a full name or username
fn initials_from(name: &str) -> String {
    let mut parts = name.split_whitespace().filter(|s| !s.is_empty());
    let first = parts
        .next()
        .and_then(|s| s.chars().next())
        .unwrap_or('U')
        .to_ascii_uppercase();
    let second = parts
        .next()
        .and_then(|s| s.chars().next())
        .map(|c| c.to_ascii_uppercase());

    if let Some(s) = second {
        format!("{}{}", first, s)
    } else {
        format!("{}", first)
    }
}

#[derive(Properties, PartialEq, Clone)]
pub struct ProfileModalProps {
    pub id: String,
    pub trigger: Html,
    pub on_close: Callback<()>,
}

#[component(ProfileModal)]
pub fn profile_modal(props: &ProfileModalProps) -> Html {
    // Integrate with ybc ModalCloserProvider (see catalog). Use the id provided by props.
    // Fallback to "id1" if empty to keep compatibility.
    let modal_id = if props.id.is_empty() {
        "id1".to_string()
    } else {
        props.id.clone()
    };
    let id_close = format!("{}-close", modal_id);
    // Access ybc ModalCloserContext via hook at top-level (hooks cannot be called inside closures)
    let modal_ctx = use_context::<ybc::ModalCloserContext>();

    // Close handler: dispatch close message to provider and call external on_close callback.
    let on_close_click = {
        let on_close = props.on_close.clone();
        let id_close = id_close.clone();
        let modal_ctx = modal_ctx.clone();
        Callback::from(move |_| {
            if let Some(ctx) = modal_ctx.as_ref() {
                // Follows ybc catalog convention: "<id>-close"
                let _ = ctx.dispatch(id_close.clone().parse().unwrap());
            }
            on_close.emit(());
        })
    };

    // Compose profile content with decorations/icons.
    let (display_name, username, email, picture) = extract_profile_from_tokens();
    let initials = initials_from(&display_name);

    let body = html! {
        <>
            <ybc::Content>
                <article class="media">
                    <div class="media-left">
                        {
                            if let Some(url) = picture.clone() {
                                html! { <ybc::Image size={Some(ybc::ImageSize::Is64x64)}><img class="is-rounded" src={url} alt="avatar" /></ybc::Image> }
                            } else {
                                html! { <div class="avatar-circle" aria-label="avatar initials">{ initials.clone() }</div> }
                            }
                        }
                    </div>
                    <div class="media-content">
                        <p class="title is-4">
                            <ybc::Icon><i class="fa-solid fa-circle-user"></i></ybc::Icon>
                            <span>{ format!(" {}", display_name) }</span>
                        </p>
                        <p class="subtitle is-6">
                            { if !username.is_empty() {
                                html! {
                                    <span class="mr-3">
                                        <ybc::Icon><i class="fa-solid fa-at"></i></ybc::Icon>
                                        <span>{ format!(" {}", username.clone()) }</span>
                                    </span>
                                }
                            } else { html! {} } }
                            { if !email.is_empty() {
                                html! {
                                    <span>
                                        <ybc::Icon><i class="fa-solid fa-envelope"></i></ybc::Icon>
                                        <span>{ format!(" {}", email.clone()) }</span>
                                    </span>
                                }
                            } else { html! {} } }
                        </p>
                    </div>
                    <div class="media-right">
                        <ybc::Image size={Some(ybc::ImageSize::Is48x48)}>
                            <img src="assets/rust-logo-32x32.png" alt="RUST logo" />
                        </ybc::Image>
                    </div>
                </article>

                <ybc::Columns classes={classes!("is-multiline", "mt-2")}>
                    <ybc::Column classes={classes!("is-half")}>
                        <ybc::Icon><i class="fa-solid fa-id-badge"></i></ybc::Icon>
                        <span class="ml-2">{ format!("App: {}", std::env!("CARGO_PKG_NAME")) }</span>
                    </ybc::Column>
                    <ybc::Column classes={classes!("is-half")}>
                        <ybc::Icon><i class="fa-solid fa-code-branch"></i></ybc::Icon>
                        <span class="ml-2">{ format!("Version: {}", std::env!("CARGO_PKG_VERSION")) }</span>
                    </ybc::Column>
                </ybc::Columns>
            </ybc::Content>
        </>
    };

    let footer = html! {
        <>
            <ybc::Button classes={classes!("is-primary")} onclick={on_close_click}>
                <ybc::Icon><i class="fa-solid fa-check"></i></ybc::Icon>
                <span>{ "Close" }</span>
            </ybc::Button>
        </>
    };

    // Use ModalCard per ybc catalog. The trigger is provided by the caller (e.g., a Navbar button).
    html! {
        <ybc::ModalCard
            id={modal_id}
            title={"Profile"}
            trigger={props.trigger.clone()}
            body={body}
            footer={footer}
        />
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
    use wasm_bindgen_test::*;

    wasm_bindgen_test_configure!(run_in_browser);

    #[test]
    fn initials_from_two_words() {
        assert_eq!(initials_from("Alice Smith"), "AS");
    }

    #[test]
    fn initials_from_single_word() {
        assert_eq!(initials_from("alice"), "A");
    }

    #[wasm_bindgen_test]
    fn extract_profile_uses_name_from_id_token() {
        let header = URL_SAFE_NO_PAD.encode(r#"{"alg":"none","typ":"JWT"}"#.as_bytes());
        let payload = URL_SAFE_NO_PAD.encode(r#"{"name":"Alice Smith"}"#.as_bytes());
        let token = format!("{}.{}.sig", header, payload);

        let win = web_sys::window().unwrap();
        let storage = win.session_storage().unwrap().unwrap();
        let _ = storage.set_item("id_token", &token);

        let (display_name, username, email, _picture) = extract_profile_from_tokens();
        assert_eq!(display_name, "Alice Smith");
        assert_eq!(username, "");
        assert_eq!(email, "");
    }

    #[wasm_bindgen_test]
    fn extract_profile_falls_back_to_access_token_username() {
        let header = URL_SAFE_NO_PAD.encode(r#"{"alg":"none","typ":"JWT"}"#.as_bytes());
        let payload = URL_SAFE_NO_PAD.encode(r#"{"preferred_username":"alice"}"#.as_bytes());
        let token = format!("{}.{}.sig", header, payload);

        let win = web_sys::window().unwrap();
        let storage = win.session_storage().unwrap().unwrap();
        let _ = storage.remove_item("id_token");
        let _ = storage.set_item("access_token", &token);

        let (display_name, username, _email, _picture) = extract_profile_from_tokens();
        assert_eq!(username, "alice");
        assert_eq!(display_name, "alice");
    }
}
