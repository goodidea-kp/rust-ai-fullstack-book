# FDX Account Management — Backend (openapi)

This repository contains the backend service implementing FDX-compliant APIs.  
It uses Rust (edition 2024), Axum, SQLx (Postgres), and dotenvy for environment configuration.

## Environment Configuration

The backend reads configuration from environment variables. A template is provided in `.env.example`.


  1. Copy the example and customize:
    ```
    cp .env.example .env
    ```

  2. Edit `.env` to match your local setup:
     - DATABASE_URL  
       Format: `postgres://USER:PASSWORD@HOST:PORT/DATABASE`  
       Example: `postgres://openapi:openapi@localhost:5432/openapi`

     - KEYCLOAK_URL  
       Base URL of Keycloak (e.g., `http://keycloak.local:8081`)

     - KEYCLOAK_REALM  
       Keycloak realm name (e.g., `fdx-realm`)

     - KEYCLOAK_CLIENT_ID  
       Public client ID (e.g., `fdx-client`)

     - PORT  
       Backend HTTP port (default `3000`)

     - STATIC_DIR  
       Path to frontend build artifacts to serve SPA assets (default `../frontend/dist`)

     - CORS_ORIGIN  
       Allowed origin for development (e.g., `http://localhost:3000` for Trunk)

  3. Load environment variables into your shell (optional; the app also calls dotenvy):
    ```
    set -a; source .env; set +a
    ```

## Run Locally

- Run database migrations automatically and start the server:
```
cargo run -p openapi
```

The server listens on `http://0.0.0.0:$PORT` (default `http://localhost:3000`).  
A simple health endpoint is available at `GET /health`.

### Authentication (S1.1)

API routes under `/fdx/v6/*` require a valid Keycloak access token via `Authorization: Bearer <token>`.
- JWKS is fetched from `${KEYCLOAK_URL}/realms/${KEYCLOAK_REALM}/protocol/openid-connect/certs`
- Keys are cached in-memory for 1 hour and refreshed on signature failures
- Error format on failure:
```json
{"error":{"code":"UNAUTHORIZED","message":"...", "details": null}}
```

Health endpoint `/health` remains public.

### Serve Frontend (S1.4)

The backend can serve the Yew frontend’s static assets directly.

- Directory: configured via STATIC_DIR (default: ../frontend/dist)
- Mount path: /
- SPA routing: unknown paths fall back to index.html so client-side router can handle them
- API routes remain under /fdx/v6/* and continue to return JSON

Set a custom static directory:
```
export STATIC_DIR=/absolute/path/to/frontend/dist
cargo run -p openapi
```

### FDX Scopes (S1.2)

Routes enforce both JWT scope claims and Keycloak roles (AND logic):
- GET /fdx/v6/accounts → requires fdx:accountbasic:read
- GET /fdx/v6/accounts/{id} → requires fdx:accountdetailed:read

Validation details:
- The JWT must include the permission in either the `scope` or `scopes` claim (space-separated values).
- The same permission must also be present in `realm_access.roles`.
- Missing/insufficient permission returns 403 with:
```json
{"error":{"code":"FORBIDDEN","message":"Insufficient permissions","details":null}}
```

## Notes

- This project uses SQLx with a Postgres database.
- Test containers are used for integration tests.
- Authentication, CORS, and static serving are implemented in later stories (S1.x and S1.4).


```bash
# Add to '/etc/hosts'
127.0.0.1       keycloak.local
```
Fix Keycloak SSL requirement for local development:

```bash
cd /opt/keycloak/bin && \
./kcadm.sh config credentials --server http://localhost:8081 --realm master --user admin --password admin && \
./kcadm.sh update realms/master -s sslRequired=NONE && \
./kcadm.sh update realms/fdx-realm -s sslRequired=NONE
```