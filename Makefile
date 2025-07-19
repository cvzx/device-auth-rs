migrate:
	sqlx migrate run --database-url $(DATABASE_URL)

sqlx-prepare:
	cargo sqlx prepare --database-url $(DATABASE_URL)

test:
	cargo test

test-unit:
	cargo test --lib

test-integration:
	DISABLE_TRACING=1 cargo test --test '*'

run:
	cargo run

check:
	cargo check --all-targets

db-reset:
	sqlx database drop -y
	sqlx database create
	sqlx migrate run

docker-run:
	podman-compose up

docker-run-deamon:
	podman-compose up -d

docker-run-db:
	podman-compose up db -d

docker-run-redis:
	podman-compose up redis -d
