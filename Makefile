migrate:
	sqlx migrate run --database-url $(DATABASE_URL)

sqlx-prepare:
	cargo sqlx prepare --database-url $(DATABASE_URL)
