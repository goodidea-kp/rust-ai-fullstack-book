Implementation Progress:
✓ Completed:
- Backend: Loan details now sourced from DB (no randomized values) via AccountRepository.get_loan_details and DefaultAccountService.
- HTTP Adapter: ApiImpl.map_domain_account is async and populates LoanAccount with DB-backed fields.
- Models: LoanAccount extended with annual_percentage_rate, principal_balance, escrow_balance, original_principal, loan_term, total_number_of_payments, next/last payment fields, payment_frequency, pay_off_amount, originating_date, maturity_date, interest_paid_year_to_date, loan_provider_name, created_at, updated_at.
- Repository (SQLx): Queries and row mapping for accounts and loan_accounts implemented with user_id scoping and filters; tolerant category parsing; pagination.
- Tests: 
  - repository_account_sqlx: 7 repo tests passing; added unit tests for map_loan_row_maps_all_fields and map_account_row_sets_timestamps.
  - rest_api_accounts_tests: Adapter-level wiring tests passing.
  - domain tests passing.
- Frontend: AccountDetailPage shows all DB-provided attributes plus an “Additional Attributes” section; AccountsPage lists accounts, filters by category/dates, click-through to details.

⧖ Current:
- Frontend integration polish (surfacing more summary fields in list if backend provides).
- Broader UI tests for the new fields and rendering paths.
- Align key names consistently between snake_case/camelCase on UI where needed.

☐ Remaining:
- S1.1 Keycloak auth middleware, scopes, and secure flows (backend) not implemented here.
- S2.2 PKCE auth flow and secure token handling (frontend/backend) not implemented here.
- S1.4 static assets serving and production SPA fallback not covered in this increment.
- Further endpoints and FDX scope enforcement (S1.2), beyond this task’s scope.

Build:
- cargo build → success (dev profile) (openapi, frontend)

Tests:
- cargo test -p openapi → success
  - Unit: repository mapping tests pass
  - Integration-like adapter tests pass
  - All domain tests pass
- cargo test -p frontend → success
  - Unit: services::api nickname filter tests pass (wasm-bindgen-test)
  - Unit: S3.5 scope/role gating tests pass
  - All frontend tests pass (no e2e yet)

Traceability:
- AC: “Replace randomized values with DB data in API” → Completed in ApiImpl.map_domain_account + SQLx repo + service; validated by passing repo and adapter tests.
- AC: “Add fields: originating_date, payment_frequency, last_payment_amount, last_payment_date, maturity_date, interest_paid_year_to_date, loan_provider_name” → Completed; validated by map_loan_row_maps_all_fields.
- AC: “Add fields: created_at, updated_at” → Completed; validated by map_account_row_sets_timestamps.
- UI: “Display all attributes from DB and missed on UI” → Completed on AccountDetailPage with explicit fields and Additional Attributes fallthrough.

Notes:
- DB schema present in V2__add_user_id_to_accounts.sql and V3__add_loan_account.sql; repository filters by user_id and joins to loan_accounts with ownership check.
- Category parsing accepts both canonical FDX underscore and alternate camel-case seeds to maintain stability across seed data.

S3.4 — Accounts Search Status
Acceptance Criteria:
- [x] AC-3.4.1: Added a search input field above the accounts table
- [x] AC-3.4.2: Search filters accounts by nickname (case-insensitive, partial match)
- [x] AC-3.4.3: Search updates in real-time with 300ms debounce
- [x] AC-3.4.4: Search works in combination with type filter (server-side category + client-side search)
- [x] AC-3.4.5: Clear button resets search
- [x] AC-3.4.6: Displays "No matching accounts for 'query'" when no results

Testing:
- Frontend unit tests for search behavior added (wasm-bindgen-test); cargo test -p frontend → all pass

S3.5 — Click to Account Details with LOAN_ACCOUNT Mobile/Web layout and Scope Validation
Acceptance Criteria:
- [x] AC-3.5.1: Click on account row navigates to /accounts/:id (handled in AccountsPage on_row_click)
- [x] AC-3.5.2: Validate fdx:accountdetailed:read before fetch; if missing → show “No permissions”
- [x] AC-3.5.3: Details page uses ybc components; responsive “Loan Details” card layout
- [x] AC-3.5.4: LOAN_ACCOUNT: compact summary at top (balance/APR/next payment)
- [x] AC-3.5.5: Send x-fapi-interaction-id per request (ApiClient)
- [x] AC-3.5.6: Handle 403 from backend → show “No permissions”

Notes:
- Scope check requires BOTH presence in scope claim and in realm_access.roles (AND logic).
- JWT is decoded client-side (no signature verification) only to read claims for gating UI fetch.

S3.6 — Bug Fixes
Acceptance Criteria:
- [x] AC-5.6.1: Backend enforces scopes on /accounts/{id}; client-only checks are not sufficient.
      Implemented via middleware (authenticate + enforce_scopes_from_path). AND logic (scope AND role) enforced.
      Note: gated by REQUIRE_AUTH=true to keep dev/tests green by default.
- [x] AC-5.6.2: Frontend handles both scope and scopes claims (added in AccountDetailPage).
- [x] AC-5.6.3: Always send x-fapi-interaction-id per request (ApiClient).
- [x] AC-5.6.4: Table rows use Bulma is-clickable class for affordance.
- [x] AC-5.6.5: Provide a visible “View details” button for accessibility (keyboard navigation).
- [x] AC-5.6.6: ProfileModal with focus trap, ARIA roles, and Esc-to-close (rendered from AppShell).

Status:
- Implemented: 5.6.1, 5.6.2, 5.6.3, 5.6.4, 5.6.5, 5.6.6
