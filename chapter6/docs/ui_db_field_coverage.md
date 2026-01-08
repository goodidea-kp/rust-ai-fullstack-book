# UI coverage of DB fields (Accounts)

Source of DB fields:
- File: openapi/src/infrastructure/repository/account_repository_sqlx.rs
- Selected columns per account row:
  - id
  - category
  - nickname
  - product_name
  - product_id
  - description
  - status
  - account_open_date
  - account_close_date
  - created_at
  - updated_at

Accounts Page (frontend/src/pages/accounts_page.rs) shows:
- account_id (id)
- nickname
- category (as category_id text)
- account_open_date (Open Date)
- account_close_date (Close Date)
- status
- product_name (when provided by backend)
- product_id (when provided by backend)
- description (when provided by backend)
- created_at (when provided by backend)
- updated_at (when provided by backend)

Not shown on Accounts Page:
- none (additional fields shown when available)

Account Detail Page (frontend/src/pages/account_detail_page.rs) shows:
- account_id (in header)
- nickname (in header; falls back to id)
- category (derived label)
- status
- product_name and product_id (combined as “Product: … (ID: …)” when present)
- account_open_date (Open Date)
- account_close_date (Close Date)
- description
- Plus many loan-specific fields (balance, next payment, various loan attributes) when available from API

Not shown on Account Detail Page:
- created_at
- updated_at

Not shown anywhere in UI:
- created_at
- updated_at

Notes:
- created_at and updated_at are present in the DB/domain layer but are not part of the OpenAPI models returned by the backend endpoint for account details. To display them, either:
  - extend backend responses to include these timestamps, or
  - add a dedicated debug/metadata section and include them from the service mapping.
