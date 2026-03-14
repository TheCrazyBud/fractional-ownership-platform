# Platform Startup Guide
**Co-Ownership Marketplace Platform**

This guide will help you run the complete platform locally for testing and development.

---

## Prerequisites

Before starting, ensure you have the following installed:

- ✅ **Rust** (1.70+) - `rustc --version`
- ✅ **Node.js** (18+) - `node --version`
- ✅ **PostgreSQL** (14+) - Database server
- ⚠️ **Docker** (optional but recommended) - For infrastructure services
- ⚠️ **Redis** (optional) - For caching
- ⚠️ **RabbitMQ** (optional) - For message queuing

---

## Quick Start (3 Steps)

### Step 1: Start Infrastructure Services

**Option A: Using Docker (Recommended)**
```powershell
# Start PostgreSQL, Redis, and RabbitMQ
docker compose up -d postgres redis rabbitmq

# Check services are running
docker compose ps
```

**Option B: Manual Installation**
- Install PostgreSQL and create database: `co_ownership_marketplace`
- Install Redis (optional)
- Install RabbitMQ (optional)

### Step 2: Start Backend API

```powershell
# Navigate to backend directory
cd backend

# Copy environment file
copy ..\.env.example .env

# Run database migrations
$env:DATABASE_URL="postgres://postgres:postgres@localhost:5432/co_ownership_marketplace"
cargo install sqlx-cli --no-default-features --features postgres
sqlx database create
sqlx migrate run

# Start the backend server
cargo run --release
```

Backend will be available at: **http://localhost:8080**

### Step 3: Start Frontend Application

```powershell
# Open a new terminal
cd frontend

# Install dependencies (first time only)
npm install

# Start development server
npm run dev
```

Frontend will be available at: **http://localhost:3000**

---

## Detailed Setup Instructions

### 1. Environment Configuration

#### Backend (.env file in root directory)
```env
# Server
SERVER_HOST=0.0.0.0
SERVER_PORT=8080

# Database (REQUIRED)
DATABASE_URL=postgres://postgres:postgres@localhost:5432/co_ownership_marketplace

# Redis (Optional - caching will be disabled if not available)
REDIS_URL=redis://localhost:6379

# RabbitMQ (Optional - async jobs will be disabled if not available)
RABBITMQ_URL=amqp://rabbitmq:rabbitmq@localhost:5672

# Blockchain RPCs
SOLANA_RPC_URL=https://api.devnet.solana.com
ETHEREUM_RPC_URL=https://eth-sepolia.g.alchemy.com/v2/YOUR_API_KEY
BITCOIN_RPC_URL=http://localhost:18332

# JWT (REQUIRED)
JWT_SECRET=your_jwt_secret_key_change_this_in_production
JWT_EXPIRATION_HOURS=24

# External Services (Optional for testing)
SUMSUB_API_KEY=test_key
CHAINALYSIS_API_KEY=test_key

# Logging
RUST_LOG=info
RUST_BACKTRACE=1
```

#### Frontend (.env.local file in frontend directory)
```env
NEXT_PUBLIC_API_URL=http://localhost:8080
NEXT_PUBLIC_SOLANA_NETWORK=devnet
NEXT_PUBLIC_SOLANA_RPC_URL=https://api.devnet.solana.com
```

### 2. Database Setup

```powershell
# Create database
psql -U postgres -c "CREATE DATABASE co_ownership_marketplace;"

# Or using sqlx-cli
cd backend
sqlx database create

# Run migrations
sqlx migrate run

# Verify migrations
sqlx migrate info
```

### 3. Backend Startup

```powershell
cd backend

# Development mode (with hot reload)
cargo watch -x run

# Production mode (optimized)
cargo run --release

# Check backend is running
curl http://localhost:8080/health
```

**Expected Output:**
```json
{
  "status": "healthy",
  "database": "connected",
  "redis": "connected",
  "version": "1.0.0"
}
```

### 4. Frontend Startup

```powershell
cd frontend

# Install dependencies (first time)
npm install

# Development mode
npm run dev

# Production build
npm run build
npm start
```

**Expected Output:**
```
▲ Next.js 14.x.x
- Local:        http://localhost:3000
- Network:      http://192.168.x.x:3000

✓ Ready in 2.3s
```

---

## Verification Checklist

### Backend Health Check
```powershell
# Test API endpoint
curl http://localhost:8080/health

# Test database connection
curl http://localhost:8080/api/health/db

# View API documentation (if Swagger is enabled)
# Open: http://localhost:8080/swagger-ui
```

### Frontend Health Check
```
1. Open browser: http://localhost:3000
2. Check home page loads
3. Check navigation works
4. Open browser console (F12) - should see no errors
```

### Database Verification
```powershell
# Connect to database
psql -U postgres -d co_ownership_marketplace

# List tables
\dt

# Check migrations
SELECT * FROM _sqlx_migrations;

# Exit
\q
```

---

## Available Services & Ports

| Service | Port | URL | Status Check |
|---------|------|-----|--------------|
| Frontend | 3000 | http://localhost:3000 | Open in browser |
| Backend API | 8080 | http://localhost:8080 | `curl http://localhost:8080/health` |
| PostgreSQL | 5432 | localhost:5432 | `psql -U postgres -l` |
| Redis | 6379 | localhost:6379 | `redis-cli ping` |
| RabbitMQ | 5672 | localhost:5672 | Management UI: http://localhost:15672 |
| RabbitMQ UI | 15672 | http://localhost:15672 | user: rabbitmq, pass: rabbitmq |

---

## Testing the Platform

### 1. Test Backend API

```powershell
# Health check
curl http://localhost:8080/health

# Test user registration (example)
curl -X POST http://localhost:8080/api/users/register `
  -H "Content-Type: application/json" `
  -d '{
    "email": "test@example.com",
    "wallet_address": "YOUR_SOLANA_WALLET_ADDRESS"
  }'

# Test asset listing (example)
curl http://localhost:8080/api/assets
```

### 2. Test Frontend

1. **Home Page**: http://localhost:3000
   - Should display landing page
   - Navigation should work

2. **Asset Discovery**: http://localhost:3000/assets
   - Should display asset listings
   - Search and filters should work

3. **Wallet Connection**:
   - Click "Connect Wallet" button
   - Should prompt for Phantom/Solflare wallet

4. **User Registration**:
   - Navigate to profile
   - Complete registration form
   - KYC flow should initiate

### 3. Test Database

```sql
-- Connect to database
psql -U postgres -d co_ownership_marketplace

-- Check users table
SELECT * FROM users LIMIT 5;

-- Check assets table
SELECT * FROM assets LIMIT 5;

-- Check migrations
SELECT * FROM _sqlx_migrations ORDER BY installed_on DESC;
```

---

## Common Issues & Solutions

### Issue 1: Backend won't start - Database connection error
**Solution:**
```powershell
# Check PostgreSQL is running
pg_isready -U postgres

# Check DATABASE_URL in .env
# Ensure format: postgres://user:password@localhost:5432/database_name

# Create database if it doesn't exist
sqlx database create
```

### Issue 2: Frontend won't start - Module not found
**Solution:**
```powershell
cd frontend
rm -rf node_modules package-lock.json
npm install
npm run dev
```

### Issue 3: Backend compiles but crashes on startup
**Solution:**
```powershell
# Check environment variables
cat .env

# Check logs
$env:RUST_LOG="debug"
cargo run

# Verify database migrations
cd backend
sqlx migrate info
```

### Issue 4: CORS errors in browser
**Solution:**
- Ensure backend is running on port 8080
- Check frontend .env.local has correct API_URL
- Restart both services

### Issue 5: Wallet connection fails
**Solution:**
- Install Phantom or Solflare wallet extension
- Ensure wallet is set to Devnet
- Check browser console for errors

---

## Development Workflow

### Making Changes

**Backend Changes:**
```powershell
# Backend auto-reloads with cargo-watch
cd backend
cargo watch -x run

# Or manual restart
cargo run
```

**Frontend Changes:**
```powershell
# Frontend auto-reloads with Next.js
cd frontend
npm run dev
# Changes are automatically reflected
```

**Database Changes:**
```powershell
# Create new migration
cd backend
sqlx migrate add migration_name

# Edit the generated SQL file in migrations/

# Run migration
sqlx migrate run
```

### Running Tests

**Backend Tests:**
```powershell
cd backend
cargo test --lib
cargo test --test integration_test
```

**Frontend Tests:**
```powershell
cd frontend
npm test
npm run test:e2e
```

---

## Stopping the Platform

### Stop All Services

```powershell
# Stop frontend (Ctrl+C in terminal)

# Stop backend (Ctrl+C in terminal)

# Stop Docker services
docker compose down

# Or stop specific services
docker compose stop postgres redis rabbitmq
```

### Clean Shutdown

```powershell
# Stop all processes
# Press Ctrl+C in each terminal

# Stop Docker containers
docker compose down

# Optional: Remove volumes (WARNING: Deletes all data)
docker compose down -v
```

---

## Production Deployment

For production deployment, see:
- `docs/BACKEND_DEPLOYMENT_GUIDE.md`
- `docs/FRONTEND_DEPLOYMENT_GUIDE.md`
- `docs/DEPLOYMENT_GUIDE.md`

---

## Monitoring & Logs

### View Logs

**Backend Logs:**
```powershell
# In backend terminal, logs appear automatically
# Or set log level
$env:RUST_LOG="debug"
cargo run
```

**Frontend Logs:**
```powershell
# In frontend terminal
# Browser console (F12) for client-side logs
```

**Docker Logs:**
```powershell
# All services
docker compose logs -f

# Specific service
docker compose logs -f postgres
docker compose logs -f redis
```

### Health Monitoring

```powershell
# Backend health
curl http://localhost:8080/health

# Database health
psql -U postgres -c "SELECT 1"

# Redis health
redis-cli ping
```

---

## Quick Reference Commands

```powershell
# Start everything
docker compose up -d postgres redis rabbitmq
cd backend && cargo run --release &
cd frontend && npm run dev &

# Stop everything
# Ctrl+C in each terminal
docker compose down

# Reset database
docker compose down -v
docker compose up -d postgres
cd backend && sqlx migrate run

# View logs
docker compose logs -f
tail -f backend/logs/app.log

# Check status
docker compose ps
curl http://localhost:8080/health
curl http://localhost:3000
```

---

## Support & Documentation

- **Backend API Docs**: http://localhost:8080/swagger-ui (if enabled)
- **Architecture**: `frontend/ARCHITECTURE.md`
- **Database Schema**: `migrations/README.md`
- **Deployment**: `docs/DEPLOYMENT_GUIDE.md`
- **Testing**: `COMPREHENSIVE_SYSTEM_TEST_REPORT.md`

---

## Next Steps

1. ✅ Start infrastructure services
2. ✅ Start backend API
3. ✅ Start frontend application
4. ✅ Test basic functionality
5. ⏳ Connect wallet and test user flows
6. ⏳ Test asset creation and trading
7. ⏳ Test governance features

**Platform is ready for testing!** 🚀

---

**Last Updated**: January 31, 2026  
**Version**: 1.0.0
