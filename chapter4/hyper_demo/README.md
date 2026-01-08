hyper_demo

A minimal Hyper + Tokio HTTP server with in-memory CRUD for simple entities. Includes example cURL commands to exercise the API.

Prerequisites
- Rust toolchain with Cargo installed

Build and Run
```
cargo run
```
Expected output:
```
HTTP server listening on http://127.0.0.1:3000
Press Ctrl+C to stop the server
```

Stop the server anytime with Ctrl+C.

Endpoints
Base URL: http://127.0.0.1:3000

- GET `/` — Welcome/info
- GET `/health` — Health check
- POST `/entities` — Create entity `{ name: string }`
- GET `/entities/{id}` — Get entity by id
- PUT `/entities/{id}` — Update entity `{ name?: string }`
- DELETE `/entities/{id}` — Delete entity by id

Note: One dummy entity is inserted at startup (random UUID). Use the create endpoint to obtain an ID easily.

cURL examples

1) Root
```
curl -s http://127.0.0.1:3000/
```

2) Health
```
curl -s http://127.0.0.1:3000/health
```

3) Create entity
```
curl -s -X POST http://127.0.0.1:3000/entities \
  -H 'Content-Type: application/json' \
  -d '{"name":"alpha"}'
```
Example response:
```
{"id":"<uuid>","name":"alpha"}
```

4) Get entity by id
```
ID=<uuid-from-create>
curl -s http://127.0.0.1:3000/entities/$ID
```

5) Update entity by id
```
ID=<uuid-from-create>
curl -s -X PUT http://127.0.0.1:3000/entities/$ID \
  -H 'Content-Type: application/json' \
  -d '{"name":"alpha-updated"}'
```

6) Delete entity by id
```
ID=<uuid-from-create>
curl -i -X DELETE http://127.0.0.1:3000/entities/$ID
```

Optional: capture ID with jq
If you have `jq` installed:
```
ID=$(curl -s -X POST http://127.0.0.1:3000/entities \
  -H 'Content-Type: application/json' \
  -d '{"name":"alpha"}' | jq -r .id)

echo "Created ID=$ID"

curl -s http://127.0.0.1:3000/entities/$ID

curl -s -X PUT http://127.0.0.1:3000/entities/$ID \
  -H 'Content-Type: application/json' \
  -d '{"name":"alpha-updated"}'

curl -i -X DELETE http://127.0.0.1:3000/entities/$ID
```

Notes
- All responses are JSON.
- The in-memory store is reset on each run.