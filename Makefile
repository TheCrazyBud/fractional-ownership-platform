.PHONY: help build test clean docker-up docker-down migrate install-tools format lint

# Default target
help:
	@echo "Co-Ownership Marketplace - Development Commands"
	@echo ""
	@echo "Setup:"
	@echo "  make install-tools    Install required development tools"
	@echo "  make setup           Complete development environment setup"
	@echo ""
	@echo "Development:"
	@echo "  make build           Build all Rust projects"
	@echo "  make run             Run the backend service"
	@echo "  make test            Run all tests"
	@echo "  make format          Format all code"
	@echo "  make lint            Run linters"
	@echo ""
	@echo "Docker:"
	@echo "  make docker-up       Start all Docker services"
	@echo "  make docker-down     Stop all Docker services"
	@echo "  make docker-logs     View Docker logs"
	@echo ""
	@echo "Database:"
	@echo "  make migrate         Run database migrations"
	@echo "  make db-reset        Reset database"
	@echo ""
	@echo "Solana:"
	@echo "  make anchor-build    Build Solana programs"
	@echo "  make anchor-test     Test Solana programs"
	@echo "  make anchor-deploy   Deploy to devnet"
	@echo ""
	@echo "Cleanup:"
	@echo "  make clean           Clean build artifacts"

# Install development tools
install-tools:
	@echo "Installing Rust toolchain..."
	rustup update stable
	rustup component add rustfmt clippy
	@echo "Installing cargo tools..."
	cargo install cargo-watch cargo-audit sqlx-cli
	@echo "Installing Solana CLI..."
	sh -c "$$(curl -sSfL https://release.solana.com/v1.17.0/install)"
	@echo "Installing Anchor CLI..."
	cargo install --git https://github.com/coral-xyz/anchor --tag v0.29.0 anchor-cli --locked
	@echo "Tools installed successfully!"

# Complete setup
setup: install-tools
	@echo "Setting up environment..."
	cp -n .env.example .env || true
	@echo "Starting Docker services..."
	docker-compose up -d postgres redis rabbitmq
	@echo "Waiting for services to be ready..."
	sleep 10
	@echo "Running database migrations..."
	cd backend && sqlx database create || true
	cd backend && sqlx migrate run
	@echo "Setup complete!"

# Build all projects
build:
	@echo "Building Rust workspace..."
	cargo build
	@echo "Building Solana programs..."
	anchor build

# Build release version
build-release:
	@echo "Building release version..."
	cargo build --release
	anchor build --verifiable

# Run backend service
run:
	cd backend && cargo run

# Run with hot reload
watch:
	cd backend && cargo watch -x run

# Run all tests
test:
	@echo "Running Rust tests..."
	cargo test --workspace --verbose
	@echo "Running Solana program tests..."
	anchor test

# Run tests with coverage
test-coverage:
	cargo install cargo-tarpaulin
	cargo tarpaulin --workspace --out Html --output-dir coverage

# Format code
format:
	@echo "Formatting Rust code..."
	cargo fmt --all
	@echo "Code formatted!"

# Run linters
lint:
	@echo "Running clippy..."
	cargo clippy --all-targets --all-features -- -D warnings
	@echo "Checking formatting..."
	cargo fmt --all -- --check
	@echo "Linting complete!"

# Security audit
audit:
	@echo "Running security audit..."
	cargo audit
	@echo "Audit complete!"

# Clean build artifacts
clean:
	@echo "Cleaning build artifacts..."
	cargo clean
	anchor clean
	rm -rf target/
	rm -rf .anchor/
	rm -rf test-ledger/
	@echo "Clean complete!"

# Docker commands
docker-up:
	docker-compose up -d

docker-down:
	docker-compose down

docker-logs:
	docker-compose logs -f

docker-rebuild:
	docker-compose down
	docker-compose build --no-cache
	docker-compose up -d

# Database commands
migrate:
	@echo "Running database migrations..."
	cd backend && sqlx migrate run

migrate-revert:
	@echo "Reverting last migration..."
	cd backend && sqlx migrate revert

migrate-status:
	@echo "Checking migration status..."
	cd backend && sqlx migrate info

db-create:
	@echo "Creating database..."
	cd backend && sqlx database create

db-drop:
	@echo "Dropping database..."
	cd backend && sqlx database drop -y

db-reset:
	@echo "Resetting database..."
	docker-compose down postgres
	docker volume rm co-ownership-marketplace_postgres_data || true
	docker-compose up -d postgres
	sleep 5
	cd backend && sqlx database create
	cd backend && sqlx migrate run

db-setup:
	@echo "Setting up database..."
	cd backend && sqlx database create || true
	cd backend && sqlx migrate run
	cd backend && sqlx migrate info

# Solana/Anchor commands
anchor-build:
	anchor build

anchor-test:
	anchor test

anchor-deploy:
	anchor deploy --provider.cluster devnet

anchor-localnet:
	solana-test-validator --reset

# Generate Solana keypair
generate-keypair:
	solana-keygen new --outfile ~/.config/solana/id.json

# Check Solana balance
check-balance:
	solana balance

# Airdrop SOL (devnet)
airdrop:
	solana airdrop 2

# Development server (all services)
dev: docker-up
	@echo "Waiting for services to start..."
	sleep 10
	make run

# Production build
prod-build: clean
	@echo "Building production artifacts..."
	cargo build --release
	anchor build --verifiable
	@echo "Production build complete!"

# CI/CD simulation
ci: format lint test audit
	@echo "CI checks passed!"
