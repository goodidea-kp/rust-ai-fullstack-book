# Frontend (Yew + Trunk)

How to build and run:

Recommended (from the frontend directory):
- Build once (outputs to dist/ by default):
  trunk build
- Serve with hot reload (dev server on http://localhost:8080):
  trunk serve

Alternatively (from the repository root):
- Build once (outputs to frontend/dist by default):
  trunk build frontend/index.html
- Serve with hot reload (dev server on http://localhost:8080):
  trunk serve frontend/index.html

Notes:
- If you see "could not find the root package of the target crate" when running from the repo root, prefer cd frontend first and use the recommended commands above.
- Ensure Rust target is installed:
  rustup target add wasm32-unknown-unknown
- Trunk reads compile-time env via `option_env!` in the app. Set at build time if needed.

### Compile-time environment variables

These are baked into the WASM at build time via `option_env!`:
- API_BASE_URL (default http://localhost:3000/fdx/v6)
- KEYCLOAK_URL (default http://localhost:8081)
- KEYCLOAK_REALM (default fdx-realm)
- KEYCLOAK_CLIENT_ID (default fdx-client)

To override, export before running Trunk:
```
export API_BASE_URL="http://localhost:3000/fdx/v6"
export KEYCLOAK_URL="http://localhost:8081"
export KEYCLOAK_REALM="fdx-realm"
export KEYCLOAK_CLIENT_ID="fdx-client"
cd frontend && trunk serve
```

### Run browser-based tests (via cargo)

We use wasm-bindgen-test with a custom cargo runner script (configured in .cargo/config.toml).
The script prefers Firefox (via geckodriver) headless; if unavailable, it falls back to Safari.

One-time setup:
- rustup target add wasm32-unknown-unknown
- Optional (recommended): brew install geckodriver

Run tests:
```
cargo test -p frontend --target wasm32-unknown-unknown
```

### Authentication and token storage

- The app uses Authorization Code Flow with PKCE to sign in to Keycloak.
- On successful callback, an access_token and expires_at_ms are stored in sessionStorage for development.
  We intentionally avoid localStorage to reduce exposure; long-lived refresh flows are deferred to backend proxy stories.

### Token expiration behavior

- The expires_at_ms is compared against the current time to decide if a user must sign in again.
- In development, once the token is expired the user should re-login. A future story will add secure refresh/revoke via backend proxy and stronger CSP/TLS headers.
