.PHONY: setup docker-up docker-down docker-logs backend-run frontend-serve e2e test build-release clean

setup:
	rustup target add wasm32-unknown-unknown
	cargo install trunk --locked || true

docker-up:
	docker compose up --build

docker-down:
	docker compose down -v

docker-logs:
	docker compose logs -f backend keycloak postgres

backend-run:
	cargo run -p openapi

frontend-serve:
	cd frontend && trunk serve

e2e:
	cd frontend && wasm-pack test --headless --firefox

build-release:
	cd frontend && trunk clean && ./build-release.sh
	cargo clean -p openapi
	cargo build -p openapi --release

clean:
	cargo clean
	cd frontend && trunk clean || true
