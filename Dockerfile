FROM rust:1.88 AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY .sqlx .sqlx
COPY src ./src
COPY config ./config

# NON-PROD MOD ONLY
ENV SQLX_OFFLINE=true

RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
      ca-certificates \
      && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/atenea-rs ./atenea-rs
COPY --from=builder /app/config ./config

EXPOSE 3000
CMD ["./atenea-rs"]
