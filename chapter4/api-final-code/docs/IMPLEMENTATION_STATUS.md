# S3.2 — Improvements Proposal Status

Implementation Progress:
- ✓ Completed:
  - Service (use case) layer introduced under src/domain/service
  - AccountService trait with async use cases (get_account_by_id, list_accounts)
  - DefaultAccountService implementation delegating to AccountRepository, plus NoopAccountService fallback
  - Main server wiring: initialize migrations/pool, construct repository and service, inject into ApiImpl
  - Tracing initialization in main and error mapping in handlers
  - Service unit tests for DefaultAccountService and NoopAccountService

- ⧖ Current:
  - API handlers map DomainAccount to AccountWithDetails and return:
    - 200 for getAccount when found
    - 200 for searchForAccounts with an array of mapped accounts
  - Mapping enriched with id, nickname, and product_name for supported categories (LOAN_ACCOUNT, LOC_ACCOUNT, ANNUITY_ACCOUNT)
  - searchForAccounts honors limit, parses offset from query parameters (string to i64, default 0), supports account_ids and date filters (start_date/end_date), and populates page metadata next/prev offsets in the response

- ☐ Remaining:
  - Implement cursor pagination (pageKey) and total counts; page metadata with next/prev offsets is partially implemented
  - Extend support for additional account categories or refine fallback behavior
  - Add integration tests for handlers verifying mapped payloads and pagination semantics
  - Expand service methods to cover additional endpoints as needed

Build:
- cargo build → success
- cargo test  → success (14 tests, 0 failures; plus 22 doc-tests)

Traceability:
- AC-1 Service contracts aligned with repository → ✓
- AC-2 Default service implementation using repository → ✓
- AC-3 Wire service into API layer → ✓
- AC-4 Build stays green → ✓
- AC-5 Add service tests → ✓

Notes:
- Service falls back to NoopAccountService if DATABASE_URL is not set or if migrations/pool creation fail, allowing the app to start gracefully
- Tracing is initialized; startup and shutdown signals are logged
- Mapping to AccountWithDetails is minimal (type-only); enrichment planned in S3.2 proposals (accountId, nickname, product data)
- Supported categories currently mapped: LOAN_ACCOUNT, LOC_ACCOUNT, ANNUITY_ACCOUNT; other categories are temporarily mapped to LoanAccount as fallback

Next Action:
- Please approve the following S3.2 next steps:
  - Implement cursor pagination (pageKey) and total counts; page metadata with next/prev offsets is partially implemented
  - Add integration tests for handlers verifying mapped payloads and pagination
  - Evaluate extending category support beyond LOAN/LOC/ANNUITY or documenting fallback
- Optionally run cargo clippy and cargo fmt to keep the quality gate green
