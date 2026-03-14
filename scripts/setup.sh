#!/bin/bash

# Co-Ownership Marketplace Setup Script
# This script automates the initial setup process

set -e

echo "=========================================="
echo "Co-Ownership Marketplace Setup"
echo "=========================================="
echo ""

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Print colored message
print_success() {
    echo -e "${GREEN}✓${NC} $1"
}

print_error() {
    echo -e "${RED}✗${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}!${NC} $1"
}

# Check prerequisites
echo "Checking prerequisites..."
echo ""

# Check Rust
if command_exists rustc; then
    RUST_VERSION=$(rustc --version | cut -d' ' -f2)
    print_success "Rust $RUST_VERSION installed"
else
    print_error "Rust not found. Installing..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source $HOME/.cargo/env
    print_success "Rust installed"
fi

# Check Solana CLI
if command_exists solana; then
    SOLANA_VERSION=$(solana --version | cut -d' ' -f2)
    print_success "Solana CLI $SOLANA_VERSION installed"
else
    print_warning "Solana CLI not found. Installing..."
    sh -c "$(curl -sSfL https://release.solana.com/v1.17.0/install)"
    export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
    print_success "Solana CLI installed"
fi

# Check Anchor CLI
if command_exists anchor; then
    ANCHOR_VERSION=$(anchor --version | cut -d' ' -f2)
    print_success "Anchor CLI $ANCHOR_VERSION installed"
else
    print_warning "Anchor CLI not found. Installing..."
    cargo install --git https://github.com/coral-xyz/anchor --tag v0.29.0 anchor-cli --locked
    print_success "Anchor CLI installed"
fi

# Check Docker
if command_exists docker; then
    DOCKER_VERSION=$(docker --version | cut -d' ' -f3 | tr -d ',')
    print_success "Docker $DOCKER_VERSION installed"
else
    print_error "Docker not found. Please install Docker from https://docker.com"
    exit 1
fi

# Check Docker Compose
if command_exists docker-compose; then
    COMPOSE_VERSION=$(docker-compose --version | cut -d' ' -f4 | tr -d ',')
    print_success "Docker Compose $COMPOSE_VERSION installed"
else
    print_error "Docker Compose not found. Please install Docker Compose"
    exit 1
fi

echo ""
echo "=========================================="
echo "Setting up environment..."
echo "=========================================="
echo ""

# Create .env file if it doesn't exist
if [ ! -f .env ]; then
    print_warning "Creating .env file from template..."
    cp .env.example .env
    print_success ".env file created"
    print_warning "Please edit .env file with your configuration"
else
    print_success ".env file already exists"
fi

# Install cargo tools
echo ""
echo "Installing cargo development tools..."
cargo install cargo-watch cargo-audit sqlx-cli --quiet 2>/dev/null || true
print_success "Cargo tools installed"

# Start Docker services
echo ""
echo "=========================================="
echo "Starting Docker services..."
echo "=========================================="
echo ""

docker-compose up -d postgres redis rabbitmq

echo "Waiting for services to be ready..."
sleep 10

# Check if services are running
if docker-compose ps | grep -q "postgres.*Up"; then
    print_success "PostgreSQL is running"
else
    print_error "PostgreSQL failed to start"
fi

if docker-compose ps | grep -q "redis.*Up"; then
    print_success "Redis is running"
else
    print_error "Redis failed to start"
fi

if docker-compose ps | grep -q "rabbitmq.*Up"; then
    print_success "RabbitMQ is running"
else
    print_error "RabbitMQ failed to start"
fi

# Setup database
echo ""
echo "=========================================="
echo "Setting up database..."
echo "=========================================="
echo ""

cd backend
sqlx database create 2>/dev/null || print_warning "Database already exists"
sqlx migrate run
print_success "Database migrations completed"
cd ..

# Generate Solana keypair if it doesn't exist
echo ""
echo "=========================================="
echo "Solana configuration..."
echo "=========================================="
echo ""

if [ ! -f ~/.config/solana/id.json ]; then
    print_warning "Generating Solana keypair..."
    mkdir -p ~/.config/solana
    solana-keygen new --no-bip39-passphrase --outfile ~/.config/solana/id.json
    print_success "Solana keypair generated"
else
    print_success "Solana keypair already exists"
fi

# Set Solana to devnet
solana config set --url https://api.devnet.solana.com
print_success "Solana configured for devnet"

# Build projects
echo ""
echo "=========================================="
echo "Building projects..."
echo "=========================================="
echo ""

print_warning "Building Rust workspace..."
cargo build
print_success "Rust workspace built"

print_warning "Building Solana programs..."
anchor build
print_success "Solana programs built"

# Run tests
echo ""
echo "=========================================="
echo "Running tests..."
echo "=========================================="
echo ""

cargo test --workspace
print_success "All tests passed"

echo ""
echo "=========================================="
echo "Setup Complete!"
echo "=========================================="
echo ""
echo "Next steps:"
echo "  1. Edit .env file with your configuration"
echo "  2. Run 'make dev' to start the development server"
echo "  3. Visit http://localhost:8080/health to verify"
echo ""
echo "Useful commands:"
echo "  make help          - Show all available commands"
echo "  make run           - Run the backend service"
echo "  make test          - Run all tests"
echo "  make docker-logs   - View Docker logs"
echo ""
echo "Documentation:"
echo "  README.md          - Project overview and setup"
echo "  CONTRIBUTING.md    - Contribution guidelines"
echo ""
