use serde::Deserialize;
use yew::prelude::*;

/// Public user object exposed via context
#[derive(Clone, PartialEq, Debug)]
pub struct User {
    pub id: String,
    pub username: Option<String>,
    pub email: Option<String>,
    pub name: Option<String>,
    pub scopes: Vec<String>,
    pub roles: Vec<String>,
}

impl User {
    pub fn display_name(&self) -> String {
        if let Some(name) = &self.name {
            if !name.is_empty() {
                return name.clone();
            }
        }
        if let Some(un) = &self.username {
            if !un.is_empty() {
                return un.clone();
            }
        }
        self.email.clone().unwrap_or_else(|| self.id.clone())
    }
}

#[derive(Deserialize, Debug)]
struct RealmAccess {
    roles: Option<Vec<String>>,
}

#[derive(Deserialize, Debug)]
struct JwtClaims {
    sub: Option<String>,
    email: Option<String>,
    preferred_username: Option<String>,
    name: Option<String>,
    scope: Option<String>,
    scopes: Option<String>,
    realm_access: Option<RealmAccess>,
}

fn base64_url_decode(input: &str) -> Option<Vec<u8>> {
    use base64::Engine;
    let engine = base64::engine::general_purpose::URL_SAFE_NO_PAD;
    // Add padding if needed
    let mut s = input.to_string();
    let rem = s.len() % 4;
    if rem != 0 {
        s.extend(std::iter::repeat('=').take(4 - rem));
    }
    engine.decode(s).ok()
}

fn decode_claims_from_token(token: &str) -> Option<JwtClaims> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() < 2 {
        return None;
    }
    let payload_b64 = parts[1];
    let payload = base64_url_decode(payload_b64)?;
    serde_json::from_slice::<JwtClaims>(&payload).ok()
}

fn read_user_from_session() -> Option<User> {
    // Read via raw Web Storage for compatibility with tests and runtime
    let storage = web_sys::window()
        .and_then(|w| w.session_storage().ok())
        .flatten()?;

    let raw = storage.get_item("access_token").ok().flatten()?;
    let token = raw.trim_matches('"').to_string();
    if token.is_empty() {
        return None;
    }

    let claims = decode_claims_from_token(&token)?;
    let id = claims.sub.unwrap_or_else(|| "unknown".into());
    let username = claims.preferred_username;
    let email = claims.email;
    let name = claims.name;

    // Scopes
    let scopes_str = claims.scopes.or(claims.scope).unwrap_or_default();
    let scopes: Vec<String> = scopes_str
        .split_whitespace()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();

    // Roles
    let roles: Vec<String> = claims
        .realm_access
        .and_then(|r| r.roles)
        .unwrap_or_default();

    Some(User {
        id,
        username,
        email,
        name,
        scopes,
        roles,
    })
}

/// Handle stored in context. Use with: let user = use_context::<UserHandle>();
pub type UserHandle = UseStateHandle<Option<User>>;

#[derive(Properties, PartialEq)]
pub struct UserContextProviderProps {
    #[prop_or_default]
    pub children: Children,
}

/// Provides UserHandle context derived from sessionStorage access_token.
/// Re-evaluated once on mount.
#[component(UserContextProvider)]
pub fn user_context_provider(props: &UserContextProviderProps) -> Html {
    let state = use_state(read_user_from_session);

    html! {
        <ContextProvider<UserHandle> context={state.clone()}>
            { for props.children.iter() }
        </ContextProvider<UserHandle>>
    }
}
