# User Stories - FDX Account Management with Keycloak Security

## Overview
This document contains user stories for implementing a secure, FDX-compliant account management system with:
- **Backend (openapi)**: Keycloak OAuth2/OIDC integration with FDX scopes
- **Frontend**: Yew WebAssembly application with protected/public routes
- Use Cargo edition 2024 as most recent

## Story Notation
- **S1.x** = Backend Security & Infrastructure
- **S2.x** = Frontend Foundation & Authentication
- **S3.x** = Protected Account Features
- **S4.x** = Integration & Deployment

## Status Markers (shown at end of story titles)
- ❌ = Not started
- ⚠️ = Partially complete / has blockers
- ✅ = Complete and verified

## Dependency Rules (in Prerequisites sections)
- ✅ = Prerequisite MUST be completed and verified
- 🔄 = Can be developed in parallel
- ⚠️ = Requires confirmation before proceeding

---

## Epic S0: Critical Foundation

### S0.1: Add user_id to Database Schema ❌

**As a** backend developer
**I want** to add user isolation to the accounts table
**So that** each account is associated with a specific user

**Prerequisites**: None - DO THIS FIRST

**Acceptance Criteria**:
- AC-0.1.0: Add to openapi/Cargo.toml 'dotenvy' with version 0.15. Modify main.rs to load environment variables from .env file in openapi/src/bin/main.rs
- AC-0.1.1: Create migration `openapi/migrations/V2__add_user_id_to_accounts.sql`
- AC-0.1.2: Add `user_id UUID NOT NULL DEFAULT gen_random_uuid()` column to accounts table. Backfill existing rows with reserved system UUID `00000000-0000-0000-0000-000000000000`.
- AC-0.1.3: Create index `idx_accounts_user_id ON accounts(user_id)`
- AC-0.1.4: Run migration on development database
- AC-0.1.5: Analyze `oepnapi/src/models/part_019.rs` and `oepnapi/src/models/part_001.rs` to create `openapi/migrations/V3__add_loan_account.sql` with determinator for loan use case. If required other files, ask to add to aider. Propose a better solution if you have it for tables connections: account to loan account details
- AC-0.1.6: Run migration on development database
- AC-0.1.7: reimplement all searches to use `user_id` from JWT to match user's accounts
- AC-0.1.8: reimplement if not implemented yet get account details to use `user_id` from JWT to match user's accounts
- AC-0.1.9: add filtering by start/end dates if provided in search parameters
- AC-0.1.10: add filtering by account type if provided in search parameters
- AC-0.1.11: add pagination support
- AC-0.1.12: add unit tests to validate all searches and get account details
 
**Testing**:
- Migration runs successfully
- Existing accounts have user_id = 'system'
- Index exists and is used in queries

**Estimated Complexity**: Low
**Files Affected**:
- `openapi/migrations/V2__add_user_id_to_accounts.sql` (new)

---

### S0.2: Create Environment Configuration ❌

**As a** developer
**I want** to document all required environment variables
**So that** setup is clear and consistent

**Prerequisites**: None

**Acceptance Criteria**:
- AC-0.2.1: Create `.env.example` in project root with all backend variables
- AC-0.2.2: Document DATABASE_URL format
- AC-0.2.3: Document Keycloak connection variables
- AC-0.2.4: Document CORS_ORIGIN for development
- AC-0.2.5: Add comments explaining each variable
- AC-0.2.6: Create README section with setup instructions

**Testing**:
- Developer can copy .env.example and fill in values
- All variables match Environment Variables Reference section

**Estimated Complexity**: Low
**Files Affected**:
- `.env.example` (new)
- `README.md` (update)

---

### S0.3: Configure CORS Middleware ❌

**As a** backend developer
**I want** to configure CORS properly
**So that** frontend can make API calls during development

**Prerequisites**: None

**Acceptance Criteria**:
- AC-0.3.1: Add `tower-http` with `cors` feature to `openapi/Cargo.toml`
- AC-0.3.2: Create CORS layer allowing origin `http://localhost:8080` for development and make the same origin by default
- AC-0.3.3: Allow credentials (for cookies/auth headers)
- AC-0.3.4: Allow headers: Authorization, Content-Type
- AC-0.3.5: Allow methods: GET, POST, PUT, DELETE, OPTIONS
- AC-0.3.6: Make CORS origin configurable via `CORS_ORIGIN` env var
- AC-0.3.7: Handle preflight OPTIONS requests correctly

**Testing**:
- Frontend at :8080 can call backend at :3000
- Preflight OPTIONS requests return 200
- Authorization header passes through CORS

**Estimated Complexity**: Low
**Files Affected**:
- `openapi/Cargo.toml`
- `openapi/src/bin/main.rs`

---

## Epic S1: Backend Security Infrastructure

### S1.1: Add Keycloak Authentication Middleware ❌

**As a** backend developer
**I want** to integrate Keycloak OAuth2/OIDC authentication
**So that** only authenticated users can access protected endpoints. Add dotenvy version 0.15 to Cargo.toml
**Use 'keycloak/realm.json' as reference

**Prerequisites**: None

**Acceptance Criteria**:
- AC-1.1.1: Add `jsonwebtoken`, `reqwest`, and `tower-http` dependencies to `openapi/Cargo.toml`
- AC-1.1.2: Create middleware to validate JWT tokens from Keycloak
- AC-1.1.3: Middleware extracts user identity (sub, email, preferred_username) from JWT claims
- AC-1.1.4: Middleware responds with 401 Unauthorized for invalid/missing tokens
- AC-1.1.5: Health endpoint `/health` remains publicly accessible
- AC-1.1.6: Add `KEYCLOAK_URL`, `KEYCLOAK_REALM`, `KEYCLOAK_CLIENT_ID` environment variables
- AC-1.1.7: Fetch Keycloak JWKS (public keys) from `{KEYCLOAK_URL}/realms/{REALM}/protocol/openid-connect/certs`
- AC-1.1.8: Cache public keys in memory with TTL (1 hour)
- AC-1.1.9: Refresh keys on validation failure to handle key rotation
- AC-1.1.10: Define standard error response format: `{"error": {"code": "UNAUTHORIZED", "message": "...", "details": null}}`
- AC-1.1.11: Use error codes: UNAUTHORIZED, FORBIDDEN, NOT_FOUND, VALIDATION_ERROR, INTERNAL_ERROR

**Testing**:
- Invalid token → 401
- Missing Authorization header → 401
- Valid Keycloak token → request proceeds
- `/health` accessible without token

**Estimated Complexity**: Medium
**Files Affected**:
- `openapi/Cargo.toml`
- `openapi/src/middleware/auth.rs` (new)
- `openapi/src/middleware/mod.rs` (new)
- `openapi/src/bin/main.rs` (wire middleware)

---

### S1.2: Implement FDX OAuth2 Scopes ❌

**As a** backend developer
**I want** to enforce FDX-recommended OAuth2 scopes
**So that** access to account data follows FDX security standards

**Prerequisites**:
- ✅ S1.1 (Keycloak middleware working)

**Acceptance Criteria**:
- AC-1.2.1: Define FDX scope constants (`fdx:accountbasic:read`, `fdx:accountdetailed:read`, `fdx:transactions:read`)
- AC-1.2.2: Create scope validation middleware/layer
- AC-1.2.3: Protect `/accounts` with `fdx:accountbasic:read` scope
- AC-1.2.4: Protect `/accounts/{accountId}` with `fdx:accountdetailed:read` scope
- AC-1.2.5: Middleware responds with 403 Forbidden if the required scope is missing
- AC-1.2.6: JWT must contain `scope` or `scopes` claim with space-separated values
- AC-1.2.7: Extract and validate `realm_access.roles` claim from JWT in addition to `scope` claim
- AC-1.2.8: Required permission MUST exist in BOTH `scope` claim AND `realm_access.roles` array (AND logic, not OR)

**Testing**:
- Token with wrong scope → 403
- Token without scope claim → 403
- Token with scope but missing role → 403
- Token with role but missing scope → 403
- Token with correct scope AND role → 200

**Estimated Complexity**: Medium
**Files Affected**:
- `openapi/src/middleware/scopes.rs` (new)
- `openapi/src/middleware/mod.rs`
- `openapi/src/server/mod.rs` (apply scope guards)

---

### S1.3: Add User Context to Repository Layer ⚠️

**Status**: Repository layer exists, but missing user_id column and UserContext filtering

**As a** backend developer
**I want** to pass authenticated user context to the repository layer
**So that** data access can be filtered by user ownership

**Prerequisites**:
- ✅ S1.1 (User identity extracted from JWT)

**Acceptance Criteria**:
- AC-1.3.1: Create `UserContext` struct with `user_id: String`, `scopes: Vec<String>`
- AC-1.3.2: Modify `AccountRepository` trait to accept `UserContext` in methods
- AC-1.3.3: Update `AccountRepositorySqlx` implementation to filter accounts by `user_id`
- AC-1.3.4: Update `AccountService` to pass `UserContext` through
- AC-1.3.5: Update API implementation to build `UserContext` from request extensions
- AC-1.3.6: Add `user_id` column to `accounts` table (migration) if not added yet
- AC-1.3.7: Refactory `AccountRepository` to return REST API related responses: `/accounts` a simple Account array from models. For `/accounts/{accountId}` return Loan account struct from parts_019.rs
- AC-1.3.8: Update `AccountService` to return Loan account struct from parts_019.rs
- AC-1.3.9: Update `AccountRepository` to return Loan account struct from parts_019.rs
- AC-1.3.10: create a test(s) to validate all endpoints

**Testing**:
- User A can only see their own accounts
- User B cannot see User A's accounts
- Missing user context → 500 or 401

**Estimated Complexity**: High
**Files Affected**:
- `openapi/src/domain/user_context.rs` (new)
- `openapi/src/domain/repository/account_repository.rs`
- `openapi/src/infrastructure/repository/account_repository_sqlx.rs`
- `openapi/src/domain/service/account_service.rs`
- `openapi/src/bin/interface/http/api_impl.rs`
- `openapi/migrations/XXXXXX_add_user_id_to_accounts.sql` (new)
- `openapi/migrations/XXXXXX_add_loan_account_details.sql` (new)

---

### S1.4: Serve Frontend Static Assets ❌

**As a** backend developer
**I want** to serve Yew WebAssembly frontend assets from the backend
**So that** the application has a single deployment endpoint
**Note**: Considree icons of different sizes in `frontend/assets/icons/`, `frontend/assets/brand/`, `frontend/assets` for future use

**Prerequisites**:
- ✅ S2.1 (Frontend builds successfully with trunk)

**Acceptance Criteria**:
- AC-1.4.1: Add `tower-http` with `fs` feature to serve static files
- AC-1.4.2: Configure route to serve `frontend/dist/` at root path `/`
- AC-1.4.3: Fallback to `index.html` for SPA routing (404 → index.html)
- AC-1.4.4: API routes remain accessible under `/accounts/*` prefix
- AC-1.4.5: CORS headers configured for local development, orient to 'same-origin' policy
- AC-1.4.6: Environment variable `STATIC_DIR` to override default path
- AC-1.4.7: Add `frontend/assets/favicon.ico` to serve as favicon
- AC-1.4.8: Add `frontend/assets/brand/logo-dark.svg` to serve as logo
- AC-1.4.9: Use `chatgpt_catalog.yaml` as catalog of UI components will be used as high priority

**Testing**:
- `GET /` → returns index.html
- `GET /assets/frontend.wasm` → returns WASM binary
- `GET /accounts` → returns JSON (not HTML)
- Non-existent route `/foo` → returns index.html (SPA routing)

**Estimated Complexity**: Low
**Files Affected**:
- `openapi/Cargo.toml`
- `openapi/src/bin/main.rs`

---

## Epic S2: Frontend Foundation & Authentication

### S2.1: Initialize Yew Project with Trunk ❌

**Status**: Frontend Cargo.toml is empty, no dependencies installed

**As a** frontend developer
**I want** to set up a Yew application with trunk build system and ybc components with recent Bulma
**So that** I can build WebAssembly applications
**Note**: Expected look and fell should be iPhone-like or similar theme on my css customization
**Note**: Consider using `ybc` components for mobile and desktop devices. For your reference use `chatgpt_catalog.yaml`

**Prerequisites**: None

**Acceptance Criteria**:
- AC-2.1.0: Add dependencies mentioned in `prompts\Cargo.toml` as desiered state to a current Cargo.toml
- AC-2.1.1: Create `frontend/index.html` with WASM script loader. Consider `propts\index.html` as a template or possible desired future state
- AC-2.1.2: Add most recent Bulma CSS: `https://cdn.jsdelivr.net/npm/bulma@latest/css/bulma.min.css`
- AC-2.1.3: Create `frontend/Trunk.toml` with proxy config for API calls
- AC-2.1.4: Add compile-time environment variables (API_BASE_URL, KEYCLOAK_URL, KEY_CLOAK_REDIRECT_URI) - document that these are baked into WASM
- AC-2.1.5: Create app design to support mobile devices, Web or Desktop or tablets with `ybc` components. Use this rule for any future components in my app.
- AC-2.1.6: Replace `main.rs` with Yew app entry point
- AC-2.1.7: `trunk build` produces `dist/` with index.html, .wasm, .js and other assets
- AC-2.1.8: `trunk serve` runs dev server on `http://localhost:8080`
- AC-2.1.9: modify `docker-compose.yml` to run KeyCloak using `keycloak/realm-0.json` as initial setup

**Testing**:
- `trunk --version` → shows version
- `trunk build` → success, creates dist/
- `trunk serve` → opens browser, shows "Hello Yew"
- Rust-side/unit & component tests: use wasm-bindgen-test with the wasm-bindgen-test-runner cargo runner.
```bash
rustup target add wasm32-unknown-unknown
cargo add --dev wasm-bindgen-test
cargo install wasm-bindgen-cli
```
file: .cargo/config.toml
```toml
[target.wasm32-unknown-unknown]
runner = "wasm-bindgen-test-runner"
```


### S2.2: Implement Login Page with Keycloak ❌

**As a** user
**I want** to log in using Keycloak
**So that** I can access my account information

**Prerequisites**:
- ✅ S2.1 (Yew app running)
- ✅ S1.1 (Keycloak backend configured)
- ⚠️ Confirm Keycloak server URL and client ID

**Acceptance Criteria**:
- AC-2.2.1: Create `LoginPage` component with "Login with Keycloak" button
- AC-2.2.2: Implement OpenID Authorization Code Flow redirect to Keycloak
- AC-2.2.3: Use example response `prompts/access_token.json` for a better understanding of the flow and auth elements
- AC-2.2.3: Implement landing page on successful login
- AC-2.2.4: Handle callback with authorization code at `/callback`
- AC-2.2.5: Exchange authorization code for access token (via backend proxy or PKCE)
- AC-2.2.6: Storing access_token in localStorage is a security risk (XSS). For a banking app, use Authorization Code + PKCE and store refresh tokens and keep tokens in-memory and use a backend token-proxy for refresh/revoke flows. Implement logout token revocation with Keycloak.
- AC-2.2.7: Display loading state during authentication
- AC-2.2.8: Display error message if authentication fails
- AC-2.2.9: Document token expiration behavior (users will be redirected to login on token expiry)
- AC-2.2.10: Store token expiry time alongside token for validation
- AC-2.2.11: Secure token flow + refresh/revoke.
  Implement Authorization Code Flow with PKCE for SPA.
  Use secure refresh cookie instead of storing long-lived tokens in localStorage.
  Add logout endpoint that revokes tokens in Keycloak.
  Files: `frontend/src/services/auth.rs`, `frontend/src/components/callback_page.rs`, `openapi/src/bin/main.rs`, `openapi/src/middleware/auth.rs`
- AC-2.2.12: TLS, secure headers, and CSP (must)
  Enforce TLS for backend and trunk dev proxies; enable HSTS, CSP, X-Frame-Options, X-Content-Type-Options.
  Files: `openapi/src/bin/main.rs` (server), `frontend/index.html`, `Trunk.toml`.
- AC-2.2.13: Audit logging (must)
  Add authenticated audit logs (who, what, when) for sensitive operations and admin review.
  Files: `openapi/src/middleware/audit.rs`.

**Testing**:
- Click "Login" → redirects to Keycloak
- Enter credentials → redirects back to app
- Token stored in localStorage
- Invalid callback → shows error message

**Estimated Complexity**: High
**Files Affected** (or propose a better structure):
- `frontend/src/components/login_page.rs` (new)
- `frontend/src/components/mod.rs` (new)
- `frontend/src/services/auth.rs` (new)
- `frontend/src/services/mod.rs` (new)
- `frontend/src/main.rs`

---

### S2.3: Create Protected and Public Route Structure ❌

**As a** frontend developer
**I want** to define protected and public routes
**So that** unauthenticated users cannot access protected pages

**Prerequisites**:
- ✅ S2.2 (Login flow working)

**Acceptance Criteria**:
- AC-2.3.1: Add `yew-router = "0.18"` dependency, if not added yet
- AC-2.3.2: Define `Route` enum with `Login`, `Callback`, `Accounts`, `AccountDetail`, `NotFound` based on `propmpts/UI-design-document.md`
- AC-2.3.3: Create `ProtectedRoute` component that checks for valid token
- AC-2.3.4: Redirect to `/login` if token missing or expired
- AC-2.3.5: Public routes: `/login`, `/callback`
- AC-2.3.6: Protected routes: `/accounts`, `/accounts/:id`
- AC-2.3.7: Add `NotFound` fallback route
- AC-2.3.8: ProtectedRoute compares Date::now() to expires_at_ms. Ensure both are milliseconds and add a small clock-skew margin (e.g., 30s) to avoid premature expiry.

**Testing**:
- Navigate to `/accounts` without token → redirects to `/login`
- Navigate to `/accounts` with token → shows AccountsPage
- Navigate to `/invalid` → shows NotFound page
- Token expiration → redirects to login
- Use wasm-pack test for full integration fow recently created components and pages.

**Estimated Complexity**: Medium
**Files Affected** (or propose a better structure):
- `frontend/Cargo.toml`
- `frontend/src/router.rs` (new)
- `frontend/src/components/protected_route.rs` (new)
- `frontend/src/main.rs`

---

### S2.4: Create App Shell with Navigation ❌

**As a** user
**I want** to see consistent navigation across all pages
**So that** I can easily navigate the application

**Prerequisites**:
- ✅ S2.3 (Routing configured)

**Acceptance Criteria**:
- AC-2.4.1: Create `AppShell` component with header, navigation, content area
- AC-2.4.2: Header shows app title "RUST Bank Account Manager"
- AC-2.4.3: Navigation bar shows links: "Accounts", "Logout"
- AC-2.4.4: Navigation only visible when authenticated
- AC-2.4.5: Logout button clears token and redirects to `/login`
- AC-2.4.6: Add basic CSS styling (inline or external)
- AC-2.4.7: Active route highlighted in navigation

**Testing**:
- Login → navigation appears
- Click "Accounts" → navigates to accounts page
- Click "Logout" → token cleared, redirects to login
- Navigation hidden on login page
- Use wasm-pack test for full integration fow recently created components and pages. Positive and negative use cases in tests

**Estimated Complexity**: Low
**Files Affected** (or propose a better structure):
- `frontend/src/components/app_shell.rs` (new)
- `frontend/src/components/mod.rs`
- `frontend/src/main.rs`
- `frontend/styles.css` (new, optional)

---

### S2.5: Create Authenticated API Client Service ❌

**As a** frontend developer
**I want** to create a reusable HTTP client with authentication
**So that** all API calls have consistent auth and error handling
**Note**: Consider using ybc components.

**Prerequisites**:
- ✅ S2.2 (Token storage working)
- ✅ S2.3 (Routing configured)

**Acceptance Criteria**:
- AC-2.5.1: Create `services/api_client.rs` with base HTTP client using `gloo-net`
- AC-2.5.2: Automatically inject Authorization header `Bearer {token}` from localStorage
- AC-2.5.3: Handle 401 response → clear token + redirect to /login
- AC-2.5.4: Handle 403 response → return error "Insufficient permissions"
- AC-2.5.5: Handle 404 response → return error "Resource not found"
- AC-2.5.6: Handle 5xx response → return error "Server error, please try again"
- AC-2.5.7: Parse error response JSON using standard format from S1.1
- AC-2.5.8: Create typed methods: `get()`, `post()`, `put()`, `delete()`
- AC-2.5.9: Base URL from compile-time environment variable
- AC-2.5.10: Add logging for all requests and responses
- AC-2.5.11: Add unit tests for all methods
- AC-2.5.12: Propose replacement for all implemented components to use ybc components from catalog if possible.

**Testing**:
- Request with valid token → includes Authorization header
- Request with no token → redirects to login
- 401 response → clears token and redirects
- Error responses parsed correctly
- Use wasm-pack test for full integration fow recently created components and pages. Positive and negative use cases in tests

**Estimated Complexity**: Medium
**Files Affected** (or propose a better structure):
- `frontend/src/services/api_client.rs` (new)
- `frontend/src/services/mod.rs`


### S2.6: extract user details from access token ❌

**As a** frontend developer
**I want** to create a reusable HTTP client with authentication
**So that** all API calls have consistent auth and error handling

**Prerequisites**:
- ✅ S2.2 (Token storage working)
- ✅ S2.3 (Routing configured)
- ✅ S2.5 (Create Authenticated API Client Service)

**Acceptance Criteria**:
- AC-2.6.1: Extract user details from access token
- AC-2.6.2: Store user details in `use_state` hook
- AC-2.6.3: User details available in `use_context` hook
- AC-2.6.4: User details available in `use_reducer` hook
- AC-2.6.5: User details available in `use_effect` hook
- AC-2.6.6: User details available in `use_callback` hook
- AC-2.6.7: User details available in `use_memo` hook
- AC-2.6.8: Add logged-in user into context
- AC-2.6.9: Show user details in AppShell component. Revisit UI design to include user details. Follow the best practices for UI design.

**Testing**:
- Request a screenshot with user details, revisit UI design if needed
- Use wasm-pack test for full integration fow recently created components and pages. Positive and negative use cases in tests 

---

## Epic S3: Protected Account Features

### S3.1: Create Accounts List Page ❌

**As a** user
**I want** to see a list of my accounts
**So that** I can view my financial accounts

**Prerequisites**:
- ✅ S2.3 (Protected routes working)
- ✅ S2.5 (API client available)
- ✅ S1.3 (Backend returns user-specific accounts)
- ⚠️ Confirm backend API returns data for authenticated user

**Acceptance Criteria**:
- AC-3.1.0: Add security support for backend API. Parse Bearer token from the Authorization header and use 'sub' it to fetch accounts. Use scope to determine access to accounts.
- AC-3.1.1: Create `AccountsPage` component. Per server requirement every request must set random UUID as `x-fapi-interaction-id`.  Show accounts not found message in case of no results. Use 'sub' value from access token as `user_id` to fetch accounts. Correct openapi supported searches for all user-related queries. Add tests.
- AC-3.1.2: Use `api_client` to fetch accounts from `GET /accounts`
- AC-3.1.3: Display loading spinner while fetching
- AC-3.1.4: Display table with columns: Account ID, Nickname, Category, Open Date, Close Date, Status, Balance (for loan use remaining loan balance, for other accounts use current balance).
- AC-3.1.5: Display error message if fetch fails
- AC-3.1.6: Display "No accounts found" if list is empty
- AC-3.1.7: Each row is clickable, navigates to `/accounts/{accountId}`

**Testing**:
- Open `/accounts` → shows loading, then list
- Backend returns error → shows error message
- Backend returns empty array → shows "No accounts"
- Click account row → navigates to detail page
- Use wasm-pack test for full integration fow recently created components and pages. Positive and negative use cases in tests

**Estimated Complexity**: Medium
**Files Affected** (or propose a better structure):
- `frontend/src/pages/accounts_page.rs` (new)
- `frontend/src/pages/mod.rs` (new)
- `frontend/src/services/api.rs` (new)
- `frontend/src/router.rs`

---

### S3.2: Add Accounts List Filter ❌

**As a** user
**I want** to filter accounts by type
**So that** I can quickly find specific account categories

**Prerequisites**:
- ✅ S3.1 (Accounts list displaying)

**Acceptance Criteria**:
- AC-3.2.1: Add filter dropdown with options: "All", "LOAN", "LOC", "ANNUITY". Default to "All". Add StartDate and EndDate filters. (add error in case of mismatched business logic of date selecten: both set or none)
  Send request with query paramater `category_id` to backend. Make sure the filter matched on response with user selection rather than switching to default.
  Add mapping from category name to ID to `AccountCategoryFilter` enum. Mapping rules are "<CATEGORY>_ACCOUNT", where in DB valuestored in `category_id` column is "<CATEGORY>_ACCOUNT", but in UI only "CATEGORY" is shown.      
- AC-3.2.2: Modify openapi spec to support filter query parameter with category. Add backend support. Add tests for filter.
- AC-3.2.3: Filter state managed with `use_state` hook
- AC-3.2.4: Accounts list updates when filter changes (server-side filtering)
- AC-3.2.5: Display count: "Showing X of Y accounts"
- AC-3.2.6: Filter resets when navigating away and back

**Testing**:
- Select "CHECKING" → only checking accounts shown
- Select "All" → all accounts shown
- No matching accounts → shows "No matching accounts"
- Count updates correctly
- Use wasm-pack test for full integration for recently created components and pages. Positive and negative use cases in tests

**Estimated Complexity**: Low
**Files Affected** (or propose a better structure):
- `frontend/src/pages/accounts_page.rs`
- `frontend/src/components/account_filter.rs` (new)

---

### S3.3: Create Account Detail Page ❌

**As a** user
**I want** to view detailed information about a specific account
**So that** I can see complete account data

**Prerequisites**:
- ✅ S3.1 (Can navigate to detail page)
- ✅ S2.5 (API client available)
- ✅ S1.2 (Backend enforces `fdx:accountdetailed:read` scope)
- ⚠️ Confirm user has `fdx:accountdetailed:read` scope in token

**Acceptance Criteria**:
- AC-3.3.1: Create `AccountDetailPage` component to display all account details avalible from JSON.
- AC-3.3.2: Extract `accountId` from route parameters.
- AC-3.3.3: add support for filtering by account ID and/or date range.
- AC-3.3.3: Use `api_client` to fetch account from `GET /accounts/{accountId}` 
- AC-3.3.4: Display loading spinner while fetching
- AC-3.3.5: Display all account fields: check corresponded openapi src/models/part_019.rs or other relevant files.
- AC-3.3.6: Display error if an account not found (404) or forbidden (403)
- AC-3.3.7: Add a "Back to Accounts" button

**Testing**:
- Navigate to `/accounts/{id}` → shows account details
- Invalid account ID → shows 404 error
- Missing scope → shows 403 error
- Click "Back" → returns to the accounts list
- Use wasm-pack test for full integration fow recently created components and pages. Positive and negative use cases in tests

**Estimated Complexity**: Medium
**Files Affected** (or propose a better structure):
- `frontend/src/pages/account_detail_page.rs` (new)
- `frontend/src/services/api.rs`
- `frontend/src/router.rs`

---

### S3.4: Add Search Functionality to Accounts List ❌

**As a** user
**I want** to implement search accounts by use of ybc component like calendar or any appropriate components, propose me a list of components
**So that** I can quickly find a specific account
**I want** to search accounts by startDate and/or endDate, or accountIds as comma separated list. Prefer to use ybc calendar components

**Prerequisites**:
- ✅ S3.2 (Filter implemented)

**Acceptance Criteria**:
- AC-3.4.1: Add a search input field above the accounts table. 
- AC-3.4.2: Search filters accounts by nickname (case-insensitive, partial match).
- AC-3.4.3: Search updates in real-time as user types (debounced, 300ms)
- AC-3.4.4: Search works in combination with type filter
- AC-3.4.5: Clear button to reset search
- AC-3.4.6: Display "No matching accounts for 'query'" when no results

**Testing**:
- Type "check" → shows accounts with "checking" in nickname
- Combine filter + search → both apply
- Clear search → shows all accounts (respecting filter)
- Empty results → shows appropriate message
- Use wasm-pack test for full integration fow recently created components and pages. Positive and negative use cases in tests

**Estimated Complexity**: Low
**Files Affected** (or propose a better structure):
- `frontend/src/pages/accounts_page.rs`
- `frontend/src/components/account_search.rs` (new)


### S3.5: Click to Account Details with LOAN_ACCOUNT Mobile/Web layout and Scope Validation
Prerequisites:
✅ S2.3 routing in place
✅ S2.5 API client with auth and error handling
✅ S1.2 backend scope enforcement
Acceptance:
- AC-3.5.1: Click on account row navigates to /accounts/:id
- AC-3.5.2:Validate fdx:accountdetailed:read before fetch; if missing → show no permissions
- AC-3.5.3:Details page uses ybc components; responsive CSS for Mobile/Web
- AC-3.5.4: LOAN_ACCOUNT: show minimal info in a compact card layout
- AC-3.5.5: Send x-fapi-interaction-id per request
- AC-3.5.6: Handle 403 from backend → show no permissions

Files (or propose a better structure):
frontend/Cargo.toml
frontend/src/router.rs
frontend/src/pages/account_detail_page.rs (new)
frontend/src/pages/accounts_page.rs (click handler tweak)
frontend/src/services/auth.rs (scope parsing)
frontend/src/services/api_client.rs (FAPI header)
frontend/styles.css (responsive tweaks)

Tests:
- Use wasm-pack test for full integration fow recently created components and pages. Positive and negative use cases in tests

### S3.6: Bug fixes
- AC-5.6.1: Ensure backend S1.2 enforces scopes on /accounts/{id}; client-only checks are not sufficient.
- AC-5.6.2: Frontend must handle both scope and scopes claims. Added in auth.rs.
- AC-5.6.3: Always send x-fapi-interaction-id per request. Added in api_client.rs.
- AC-5.6.4: Table rows require is-clickable Bulma class for affordance.
- AC-5.6.5: For accessibility, also provide a visible “View details” button if needed (keyboard navigation).
- AC-5.6.6: ProfileModal inside ybc::ModalCloserProvider: ensure focus trap, ARIA attributes, and keyboard close support for accessibility.
---

## Epic S4: Integration & Deployment

### S4.1: Integration Testing with Testcontainers ❌

**As a** developer
**I want** to run integration tests with Keycloak and Postgres
**So that** I can verify the complete authentication flow

**Prerequisites**:
- ✅ S1.2 (Scopes implemented)
- ✅ S1.3 (User context working)

**Acceptance Criteria**:
- AC-4.1.1: Add `testcontainers` with Keycloak image to `openapi/Cargo.toml`
- AC-4.1.2: Create test that starts Keycloak + Postgres containers
- AC-4.1.3: Configure test realm with FDX scopes
- AC-4.1.4: Create test users with different scope sets
- AC-4.1.5: Test: User A can access own accounts, cannot access User B's accounts
- AC-4.1.6: Test: Request without token → 401
- AC-4.1.7: Test: Request with wrong scope → 403

**Testing**:
- `cargo test --test integration_auth` → all pass
- Tests run in CI/CD pipeline

**Estimated Complexity**: High
**Files Affected**:
- `openapi/Cargo.toml`
- `openapi/tests/integration_auth.rs` (new)
- `openapi/tests/helpers/keycloak.rs` (new)

---

### S4.2: End-to-End Testing Setup ❌

**As a** developer
**I want** to run E2E tests for the frontend
**So that** I can verify user workflows

**Prerequisites**:
- ✅ S3.3 (All pages implemented)
- ✅ S1.4 (Frontend served by backend)

**Acceptance Criteria**:
- AC-4.2.1: Add `wasm-bindgen-cli` to frontend dependencies
- AC-4.2.2: Create test that simulates login flow (headless browser)
- AC-4.2.3: Test: Login → redirects to accounts page
- AC-4.2.4: Test: Click account → shows detail page
- AC-4.2.5: Test: Logout → returns to login page
- AC-4.2.6: Tests run with `wasm-bindgen-cli`

**Testing**:
- `wasm-bindgen-cli` need to be used for tests

**Estimated Complexity**: High
**Files Affected** (or propose a better structure):
- `frontend/Cargo.toml`
- `frontend/tests/e2e.rs` (new)

---

### S4.3: Production Build & Optimization ❌

**As a** developer
**I want** to optimize the WASM binary for production
**So that** the application loads quickly

**Prerequisites**:
- ✅ S2.1 (Trunk build working)

**Acceptance Criteria**:
- AC-4.3.1: Configure `trunk build --release` for production
- AC-4.3.2: Enable `wasm-opt -Os` optimization in Trunk.toml
- AC-4.3.3: WASM binary size < 500KB (gzipped)
- AC-4.3.4: Add `[profile.release]` optimizations to frontend Cargo.toml
- AC-4.3.5: Configure asset caching headers in backend
- AC-4.3.6: Add `trunk clean` to CI/CD pipeline

**Testing**:
- `trunk build --release` → dist/frontend.wasm < 500KB gzipped
- Lighthouse score > 90
- Initial load time < 2s on 3G

**Estimated Complexity**: Low
**Files Affected**:
- `frontend/Trunk.toml`
- `frontend/Cargo.toml`
- `openapi/src/bin/main.rs` (caching headers)

---

### S4.4: Docker Compose Setup ❌

**As a** developer
**I want** to run the entire stack with Docker Compose
**So that** deployment is simplified

**Prerequisites**:
- ✅ S1.4 (Backend serves frontend)
- ✅ S4.3 (Production build ready)

**Acceptance Criteria**:
- AC-4.4.1: Update `docker-compose.yml` to include:
    - Postgres
    - Keycloak
    - Backend (with built frontend assets)
- AC-4.4.2: Add Dockerfile for backend with multi-stage build
- AC-4.4.3: Build frontend in Dockerfile stage, copy dist/ to backend
- AC-4.4.4: Keycloak auto-configured with realm import
- AC-4.4.5: Environment variables configured via `.env` file
- AC-4.4.6: `docker-compose up` starts all services
- AC-4.4.7: Application accessible at `http://localhost:3000`

**Testing**:
- `docker-compose up` → all services start
- Open browser → login works
- Database persistence works
- Stop/restart → state preserved

**Estimated Complexity**: Medium
**Files Affected**:
- `docker-compose.yml`
- `Dockerfile` (new, root)
- `.env.example` (new)
- `keycloak/realm-export.json` (new)

---

## Environment Variables Reference

### Backend (openapi) - `.env`
```bash
# Database
DATABASE_URL=postgres://user:pass@localhost:5432/fdx_accounts

# Keycloak
KEYCLOAK_URL=http://localhost:8081
KEYCLOAK_REALM=fdx-realm
KEYCLOAK_CLIENT_ID=fdx-client

# Server
PORT=3000
STATIC_DIR=../frontend/dist  # Path to frontend build artifacts

# CORS (development)
CORS_ORIGIN=http://localhost:8080
```

### Frontend - Compile-time (embedded in WASM at build)
```bash
# NOTE: These are COMPILE-TIME variables baked into WASM
# Different builds required for different environments

API_BASE_URL=http://localhost:3000/fdx/v6
KEYCLOAK_URL=http://localhost:8081
KEYCLOAK_REALM=fdx-realm
KEYCLOAK_CLIENT_ID=fdx-client
KEYCLOAK_REDIRECT_URI=http://localhost:8080/callback
```

### Development Workflow
```bash
# Terminal 1: Backend
cd openapi
cargo run

# Terminal 2: Frontend (dev server with hot reload)
cd frontend
trunk serve

# Access:
# - Frontend: http://localhost:8080
# - Backend API: http://localhost:3000
# - Frontend calls backend via CORS
```

---

## FDX OAuth2 Scopes Reference

| Scope                      | Description                    | Required For |
|----------------------------|--------------------------------|--------------|
| `openid`                   | OpenID Connect authentication  | All authenticated requests |
| `full_name`                | User full name                 | Login |
| `fdx:accountbasic:read`    | Read basic account info (list) | GET /accounts |
| `fdx:accountdetailed:read` | Read detailed account info     | GET /accounts/{id} |
| `fdx:transactions:read`    | Read transaction history       | Future: GET /accounts/{id}/transactions |

---

## Notes

- All backend stories assume Axum framework (already in use)
- Frontend uses Yew 0.21 with function components and hooks
- Frontend environment variables are COMPILE-TIME (baked into WASM at build)
- Token expiration: Users redirected to login when token expires (no refresh flow in MVP)
- Token refresh flow recommended for production (add as future story)
- PKCE flow recommended for production (not included in MVP)
- Error response format standardized in S1.1 and used throughout
- CORS configured for development (frontend :8080, backend :3000)
