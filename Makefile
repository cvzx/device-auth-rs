# Variables
BINARY_NAME := device_auth-rs
DATABASE_URL ?= postgres://localhost/device_auth_dev
REDIS_URL ?= redis://localhost:6379
RUST_LOG ?= info,device_auth_rs=debug

# Colors for help text
CYAN := \033[36m
RESET := \033[0m

.PHONY: help all build run dev test clean migrate docker lint fmt

# Default target
all: build

help: ## Show this help message
	@echo "Available targets:"
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "$(CYAN)%-20s$(RESET) %s\n", $$1, $$2}'

# Development
dev: ## Run with auto-reload (using bacon)
	@bacon run

run: ## Run the application
	@cargo run

build: ## Build the application in release mode
	@cargo build --release

build-dev: ## Build the application in debug mode
	@cargo build

clean: ## Clean build artifacts
	@cargo clean
	@rm -rf target/

# Testing
test: ## Run all tests with nextest
	@cargo nextest run

test-unit: ## Run unit tests only
	@cargo nextest run --lib

test-integration: ## Run integration tests only
	@cargo nextest run --test '*'

test-v: ## Run tests with verbose output
	@cargo nextest run --no-capture

test-coverage: ## Run tests with coverage (requires cargo-llvm-cov)
	@cargo llvm-cov nextest --html
	@echo "Coverage report generated at target/llvm-cov/html/index.html"

# Code Quality
check: ## Check all targets without building
	@cargo check --all-targets

lint: ## Run clippy linter
	@cargo clippy -- -D warnings

fmt: ## Format code
	@cargo fmt

fmt-check: ## Check code formatting without modifying
	@cargo fmt -- --check

audit: ## Check for security vulnerabilities
	@cargo audit

# Database
migrate: ## Run database migrations
	@sqlx migrate run --database-url $(DATABASE_URL)

migrate-revert: ## Revert last migration
	@sqlx migrate revert --database-url $(DATABASE_URL)

sqlx-prepare: ## Prepare SQLx offline queries
	@cargo sqlx prepare --database-url $(DATABASE_URL)

db-create: ## Create database
	@sqlx database create --database-url $(DATABASE_URL)

db-drop: ## Drop database
	@sqlx database drop -y --database-url $(DATABASE_URL)

db-reset: ## Reset database (drop, create, migrate)
	@$(MAKE) db-drop
	@$(MAKE) db-create
	@$(MAKE) migrate

# Docker
docker-build: ## Build Docker image
	@docker build -t $(BINARY_NAME) .

docker-run: ## Run all services with docker-compose
	@docker-compose up

docker-run-dbs: ## Run all services with docker-compose
	@docker-compose up db -d
	@docker-compose up redis -d

docker-run-daemon: ## Run all services in background
	@docker-compose up -d

docker-run-db: ## Run PostgreSQL only
	@docker-compose up db -d

docker-run-redis: ## Run Redis only
	@docker-compose up redis -d

docker-stop: ## Stop all services
	@docker-compose stop

docker-down: ## Stop and remove containers
	@docker-compose down

docker-logs: ## Show container logs
	@docker-compose logs -f

# Monitoring
monitor-up: ## Start monitoring stack (Prometheus, Grafana, cAdvisor)
	@cd monitoring && docker-compose up -d
	@echo "Grafana: http://localhost:3000 (admin/admin)"
	@echo "Prometheus: http://localhost:9090"
	@echo "cAdvisor: http://localhost:8080"

monitor-down: ## Stop monitoring stack
	@cd monitoring && docker-compose down

# Installation
install-tools: ## Install development tools
	@echo "Installing bacon..."
	@cargo install bacon
	@echo "Installing cargo-nextest..."
	@cargo install cargo-nextest
	@echo "Installing cargo-llvm-cov..."
	@cargo install cargo-llvm-cov
	@echo "Installing sqlx-cli..."
	@cargo install sqlx-cli
	@echo "Installing cargo-audit..."
	@cargo install cargo-audit
	@echo "Done!"

# Release
release-build: ## Build optimized binary for release
	@cargo build --release --locked
	@strip target/release/$(BINARY_NAME)
	@echo "Binary size: $$(du -h target/release/$(BINARY_NAME) | cut -f1)"

# Benchmarks
bench: ## Run benchmarks
	@cargo bench

# Documentation
docs: ## Generate and open documentation
	@cargo doc --open

docs-private: ## Generate documentation including private items
	@cargo doc --document-private-items --open
