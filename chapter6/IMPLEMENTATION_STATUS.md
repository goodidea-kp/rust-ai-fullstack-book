Implementation Progress:
✓ Completed: S0.1 AC-0.1.0 (load .env via dotenvy), AC-0.1.1 (created V2 migration file), AC-0.1.2 (backfill system UUID in migration), AC-0.1.3 (index on user_id), AC-0.1.5 (created V3 migration: loan_accounts with LOAN_ACCOUNT determinator), AC-0.1.7 (plumb user_id through repository/service and filter by it), AC-0.1.8 (get by id now filters by user_id), AC-0.1.9 (date filtering implemented), AC-0.1.10 (category/type filter wiring from API), AC-0.1.11 (pagination via limit/offset), S0.2 AC-0.2.1–AC-0.2.6 (.env.example, README docs), S0.3 AC-0.3.1–AC-0.3.7 (CORS configured, origin env-driven, preflight OPTIONS), S1.1 AC-1.1.1–AC-1.1.11 (Keycloak JWT auth middleware, JWKS caching with TTL and rotation, health public, standardized UNAUTHORIZED errors), S1.2 AC-1.2.1–AC-1.2.8 (FDX scopes enforced; AND check across scope claim and roles; 403 on missing), S1.3 AC-1.3.1–AC-1.3.6 (UserContext wired through repo/service/API; repo queries filter by user_id; tests updated), S1.4 AC-1.4.1–AC-1.4.7 (Serve static SPA assets from STATIC_DIR at '/', SPA fallback to index.html, API routes under /fdx/v6/*), S2.1 AC-2.1.0–AC-2.1.9 (Yew app + Trunk initialized, Bulma added, proxy config, compile-time envs, App entry, trunk build/serve OK, wasm-bindgen tests configured; docker-compose includes Keycloak with realm import), S2.2 AC-2.2.1–AC-2.2.5, AC-2.2.7–AC-2.2.10 (Login page, Callback flow with PKCE, loading/error states, token + expiry in sessionStorage; docs updated), S2.3 AC-2.3.1–AC-2.3.8 (Protected/public routes with yew-router; 30s clock-skew; NotFound fallback), S2.4 AC-2.4.1–AC-2.4.7 (AppShell navbar with title, Accounts link, auth-only nav, Logout, active route)
⧖ Current: S3.1 AC-3.1.0–AC-3.1.7 (Accounts list page) — next to implement
☐ Remaining: S3.1, S3.2, S3.3, S3.4, S3.5, S3.6, S4.1, S4.2, S4.3, S4.4

Build: cargo build → success
Tests: cargo test → all passing (unit + integration); Frontend wasm (Firefox headless via wasm-bindgen-test-runner configured in .cargo/config.toml) → passing; protected_route.rs, navigation.rs, and api_client.rs tests passing
Traceability: S0.1 — AC-0.1.0 ✓, AC-0.1.1 ✓, AC-0.1.2 ✓, AC-0.1.3 ✓, AC-0.1.5 ✓, AC-0.1.7 ✓, AC-0.1.8 ✓, AC-0.1.9 ✓, AC-0.1.10 ✓, AC-0.1.11 ✓, AC-0.1.12 ✓

How to run migrations locally (dev):
- Ensure DATABASE_URL is set (see .env). Then start the backend which auto-runs migrations (applies V2 and V3):
```bash
set -a; source .env; set +a
cargo run -p openapi
```

Use #implement-story-status to refresh this status.
Last updated: 2025-11-11 — S2.6 user context implemented; all WASM tests passing → starting S3.1
Next: Use #implement-story S2.6 to begin implementation.

Verification (S1.1):
- Build: cargo build -p openapi → success
- Run: cargo run -p openapi → server starts; /health returns 200 without auth
- Auth: Missing/invalid Authorization header on /fdx/v6/* → 401 with {"error":{"code":"UNAUTHORIZED",...}}
- JWKS: Keys cached with 1h TTL; cache refreshes on validation failure (handles key rotation)

Verification (S1.2):
- GET /fdx/v6/accounts without required scope/role → 403 FORBIDDEN with standardized error JSON
- GET /fdx/v6/accounts/{id} without required scope/role → 403 FORBIDDEN
- Token with scope but missing role → 403
- Token with role but missing scope → 403
- Token with both → 200

Verification (S1.4):
- GET / → serves index.html from STATIC_DIR
- GET /assets/app.wasm → returns WASM file from STATIC_DIR
- Unknown path (e.g., /foo) → returns index.html for SPA routing
- API routes (e.g., GET /fdx/v6/accounts) still return JSON and are not intercepted by static handler

Verification (S2.1):
- Trunk dev server runs: cd frontend && trunk serve → http://localhost:8080 shows "Hello Yew"
- Bulma CSS loads; basic App renders and router wiring works
- Compile-time envs visible in Dev Info (debug): API_BASE_URL, KEYCLOAK_URL, KEYCLOAK_REALM, KEYCLOAK_CLIENT_ID, KEYCLOAK_REDIRECT_URI
- Frontend wasm tests via cargo runner pass:
  cargo test -p frontend --target wasm32-unknown-unknown

Verification (S2.2):
- Click "Login with Keycloak" → redirects to Keycloak authorize URL with PKCE code_challenge
- After login, /callback processes code; on success stores access_token and expires_at_ms in sessionStorage; navigates to Home
- On error, CallbackPage shows a red error message and a “Back to Login” button
- UI verified ✓

Verification (S2.3):
- Navigate to /accounts without token → redirected to /login and sees "Redirecting to login..." message
- Set access_token and future expires_at_ms in sessionStorage → /accounts shows "Accounts" protected placeholder
- Navigate to /accounts/123 with valid token → shows protected detail placeholder with the id
- Unknown path /foo → shows 404 Not Found view
- WASM tests: protected_route.rs (redirect/allow) pass ✓
- UI verified ✓

S2.3 status: Complete — ProtectedRoute implemented; /accounts and /accounts/:id are guarded with 30s clock-skew; public routes /login and /callback available; NotFound fallback present.

S2.4 status: Complete — Navigation verified; tests passing
Verification (S2.4):
- Navbar brand shows "RUST Bank Account Manager"
- Navigation menu is shown only when authenticated
- Accounts link is highlighted when on /accounts
- Logout clears access_token and expires_at_ms and redirects to /login
- WASM tests: navigation.rs (auth-only nav visibility and highlight) pass ✓

S2.5 status: Complete — API client implemented; tests passing
Verification (S2.5):
- Base URL read from compile-time env (API_BASE_URL); default http://localhost:3000/fdx/v6
- Sends x-fapi-interaction-id (UUID v4) with every request
- Injects Authorization: Bearer {token} from sessionStorage when present
- Standardized error parsing (UNAUTHORIZED, FORBIDDEN, NOT_FOUND, INTERNAL_ERROR); 401 triggers session clear and redirect to /login
- Methods implemented: get, post, put, delete; request/response logging enabled
- WASM tests: api_client.rs (base_url, auth header present/absent, error mapping, UUID) pass ✓
- UI components alignment (S2.5.12): ybc components adopted where appropriate (Buttons and Messages) while retaining Bulma navbar structure to keep existing navigation tests stable

S2.6 status: Complete — User context implemented; navbar shows signed-in user
Verification (S2.6):
- access_token claims parsed on mount into User state (id, preferred_username, email, name, scopes, roles)
- User provided via ContextProvider; components can use use_context<UserHandle>()
- AppShell shows 'Signed in as {display_name} (email)' when available
- Storage reads use Web Storage to work in tests and runtime
- All WASM tests pass ✓

Commands (S2.1):
- cd frontend && trunk serve
- cargo test -p frontend --target wasm32-unknown-unknown

Commands (Keycloak dev):
- docker compose -f openapi/docker-compose.yml up -d keycloak
