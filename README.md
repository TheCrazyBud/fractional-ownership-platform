# Universal Co-Ownership Marketplace Platform

A blockchain-based platform enabling fractional ownership of real-world and digital assets through multi-chain payments (BTC, ETH, SOL) and Solana-based ownership tokens.

## Architecture

- **Backend**: Rust (Actix-web, Tokio, SQLx)
- **Blockchain**: Solana (Anchor framework)
- **Database**: PostgreSQL
- **Cache**: Redis
- **Message Queue**: RabbitMQ
- **Frontend**: React/Next.js (to be implemented)

## Prerequisites

- Rust 1.75 or later
- Solana CLI 1.17 or later
- Anchor CLI 0.29 or later
- Docker and Docker Compose
- PostgreSQL 16
- Redis 7
- RabbitMQ 3
- Node.js 18+ (for Anchor tests)

## Quick Start with Docker

1. Clone the repository:
```bash
git clone <repository-url>
cd co-ownership-marketplace
```

2. Copy environment variables:
```bash
cp .env.example .env
```

3. Start all services with Docker Compose:
```bash
docker-compose up -d
```

4. Check service health:
```bash
docker-compose ps
```

5. View logs:
```bash
docker-compose logs -f backend
```

## Local Development Setup

### 1. Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### 2. Install Solana CLI

```bash
sh -c "$(curl -sSfL https://release.solana.com/v1.17.0/install)"
export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
```

### 3. Install Anchor CLI

```bash
cargo install --git https://github.com/coral-xyz/anchor --tag v0.29.0 anchor-cli --locked
```

### 4. Set up PostgreSQL

```bash
# Using Docker
docker run -d \
  --name co-ownership-postgres \
  -e POSTGRES_DB=co_ownership_marketplace \
  -e POSTGRES_USER=postgres \
  -e POSTGRES_PASSWORD=postgres \
  -p 5432:5432 \
  postgres:16-alpine

# Run migrations
cd backend
sqlx database create
sqlx migrate run
```

### 5. Set up Redis

```bash
docker run -d \
  --name co-ownership-redis \
  -p 6379:6379 \
  redis:7-alpine
```

### 6. Set up RabbitMQ

```bash
docker run -d \
  --name co-ownership-rabbitmq \
  -e RABBITMQ_DEFAULT_USER=rabbitmq \
  -e RABBITMQ_DEFAULT_PASS=rabbitmq \
  -p 5672:5672 \
  -p 15672:15672 \
  rabbitmq:3-management-alpine
```

### 7. Configure Environment

```bash
cp .env.example .env
# Edit .env with your configuration
```

### 8. Build and Run Backend

```bash
cd backend
cargo build
cargo run
```

The backend will be available at `http://localhost:8080`

### 9. Build Solana Programs

```bash
anchor build
```

### 10. Run Tests

```bash
# Backend tests
cargo test --workspace

# Solana program tests
anchor test
```

## Project Structure

```
.
├── backend/                 # Rust backend service
│   ├── src/
│   │   ├── main.rs         # Application entry point
│   │   ├── config.rs       # Configuration management
│   │   ├── error.rs        # Error handling
│   │   ├── models/         # Data models
│   │   ├── repositories/   # Database access layer
│   │   ├── services/       # Business logic
│   │   └── middleware/     # HTTP middleware
│   └── Cargo.toml
├── programs/               # Solana programs (Anchor)
│   ├── ownership-token/   # SPL token with extensions
│   ├── escrow/            # Secondary market escrow
│   ├── governance/        # DAO governance
│   └── multisig/          # Multi-signature wallet
├── migrations/            # Database migrations
├── docker-compose.yml     # Docker services configuration
├── Dockerfile            # Backend Docker image
├── Anchor.toml           # Anchor configuration
├── Cargo.toml            # Workspace configuration
└── README.md

```

## Development Workflow

### Running the Backend

```bash
cd backend
cargo run
```

### Running with Hot Reload

```bash
cargo install cargo-watch
cargo watch -x run
```

### Running Tests

```bash
# All tests
cargo test --workspace

# Specific package
cargo test -p backend

# With output
cargo test -- --nocapture

# Property-based tests
cargo test --features proptest
```

### Building Solana Programs

```bash
# Build all programs
anchor build

# Build specific program
anchor build -p ownership-token

# Deploy to devnet
anchor deploy --provider.cluster devnet
```

### Database Migrations

```bash
# Create new migration
sqlx migrate add <migration_name>

# Run migrations
sqlx migrate run

# Revert last migration
sqlx migrate revert
```

## API Endpoints

### Health Check
```
GET /health
```

Returns service health status.

### User Service (Task 5)
- `POST /api/users/register` - Register new user
- `POST /api/users/login` - Authenticate user
- `GET /api/users/:id` - Get user profile
- `PATCH /api/users/:id` - Update user profile

### Asset Service (Task 7)
- `POST /api/assets` - Create asset listing
- `GET /api/assets` - List assets
- `GET /api/assets/:id` - Get asset details
- `POST /api/assets/:id/documents` - Upload documents

### Payment Service (Task 10)
- `POST /api/payments` - Initiate payment
- `GET /api/payments/:id` - Get payment status

### Governance Service (Task 12)
- `POST /api/proposals` - Create proposal
- `GET /api/proposals/:id` - Get proposal details
- `POST /api/proposals/:id/vote` - Cast vote

## Monitoring

### Datadog Integration

Set the following environment variables:
```bash
DATADOG_API_KEY=your_api_key
DATADOG_APP_KEY=your_app_key
```

### Sentry Integration

Set the following environment variable:
```bash
SENTRY_DSN=your_sentry_dsn
```

### Logs

Logs are output in JSON format for easy parsing:
```bash
# View backend logs
docker-compose logs -f backend

# View all logs
docker-compose logs -f
```

## Testing

### Backend Tests

#### Unit Tests
```bash
cargo test --lib
```

#### Integration Tests
```bash
cargo test --test '*'
```

#### Property-Based Tests
```bash
cargo test --features proptest
```

### Solana Program Tests

#### Quick Setup & Test (Windows)
```powershell
# One-time setup (15-20 minutes)
.\scripts\setup-solana-tools.ps1

# Quick test all programs (5-10 minutes)
.\scripts\test-solana-programs.ps1

# Comprehensive test with reports (10-20 minutes)
.\scripts\test-solana-comprehensive.ps1
```

#### Manual Testing
```bash
# Build all programs
anchor build

# Run all tests
anchor test

# Test specific program
cd programs/ownership-token
cargo test

# Deploy to devnet
anchor deploy --provider.cluster devnet
```

#### Documentation
For complete Solana testing documentation, see:
- **Quick Start**: `SOLANA_SETUP_SUMMARY.md`
- **Complete Guide**: `SOLANA_SETUP_GUIDE.md`
- **Command Reference**: `SOLANA_QUICK_REFERENCE.md`
- **Navigation**: `SOLANA_INDEX.md`

## Security

### Audit Dependencies
```bash
cargo install cargo-audit
cargo audit
```

### Check for Vulnerabilities
```bash
cargo install cargo-deny
cargo deny check
```

## Contributing

1. Create a feature branch
2. Make your changes
3. Run tests: `cargo test --workspace`
4. Run linter: `cargo clippy --all-targets --all-features`
5. Format code: `cargo fmt --all`
6. Submit a pull request

## License

MIT

## Support

For issues and questions, please open an issue on GitHub.
