pub const KEY_ACCESS_TOKEN: &str = "access_token";
pub const KEY_EXPIRES_AT_MS: &str = "expires_at_ms";
pub const KEY_PKCE_STATE: &str = "pkce_state";
pub const KEY_PKCE_VERIFIER: &str = "pkce_verifier";
pub const KEY_ID_TOKEN: &str = "id_token";
pub const KEY_THEME: &str = "theme";

/// Read a value from sessionStorage and trim possible JSON quotes.
pub fn read_session_string(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|w| w.session_storage().ok().flatten())
        .and_then(|s| s.get_item(key).ok().flatten())
        .map(|raw| raw.trim_matches('"').to_string())
}

/// Convenience accessor for the access_token.
pub fn read_access_token_from_session() -> Option<String> {
    read_session_string(KEY_ACCESS_TOKEN)
}

/// Read a value from localStorage and trim possible JSON quotes.
pub fn read_local_string(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(key).ok().flatten())
        .map(|raw| raw.trim_matches('"').to_string())
}

/// Write a value to localStorage. Returns true on success.
pub fn write_local_string(key: &str, value: &str) -> bool {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .map(|s| s.set_item(key, value).is_ok())
        .unwrap_or(false)
}

/// Convenience accessor for theme; defaults to "light".
pub fn read_theme_from_local() -> String {
    read_local_string(KEY_THEME).unwrap_or_else(|| "light".to_string())
}
