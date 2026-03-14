# How to Run the Co-Ownership Marketplace Platform

## Quick Start (3 Commands)

```powershell
# 1. Run the startup script
.\start-platform.ps1

# 2. Choose option 3 (Start Both Services)

# 3. Open your browser
# Frontend: http://localhost:3000
# Backend API: http://localhost:8080
```

That's it! The platform will start in two separate terminal windows.

---

## What You Need

### Required
- ✅ **Rust** - Backend language
- ✅ **Node.js** - Frontend framework
- ✅ **PostgreSQL** - Database

### Optional
- ⚠️ **Docker** - For easy infrastructure setup (not required)
- ⚠️ **Redis** - For caching (platform works without it)
- ⚠️ **RabbitMQ** - For async jobs (platform works without it)

---

## Step-by-Step Instructions

### 1. Install Prerequisites

**Install Rust:**
```powershell
# Download and run installer from:
https://rustup.rs/

# Verify installation
cargo --version
```

**Install Node.js:**
```powershell
# Download and install from:
https://nodejs.org/

# Verify installation
node --version
npm --version
```

**Install PostgreSQL:**
```powershell
# Download and install from:
https://www.postgresql.org/download/windows/

# During installation:
# - Set password for postgres user
# - Remember the port (default: 5432)
# - Add to PATH when prompted

# Verify installation
psql --version
```

### 2. Setup Database

```powershell
# Option A: Use the startup script
.\start-platform.ps1
# Choose option 4 (Setup Database)

# Option B: Manual setup
cd backend
cargo install sqlx-cli --no-default-features --features postgres
sqlx database create
sqlx migrate run
cd ..
```

### 3. Start the Platform

```powershell
# Use the startup script (EASIEST)
.\start-platform.ps1

# Choose option 3 to start both services
# Two new terminal windows will open:
# - Window 1: Backend API (port 8080)
# - Window 2: Frontend (port 3000)
```

### 4. Verify Everything Works

```powershell
# Check status
.\check-platform-status.ps1

# Or manually check:
# Backend: http://localhost:8080/health
# Frontend: http://localhost:3000
```

---

## Alternative: Manual Startup

If you prefer to start services manually:

### Terminal 1 - Backend
```powershell
cd backend
cargo run --release
```

### Terminal 2 - Frontend
```powershell
cd frontend
npm install  # First time only
npm run dev
```

---

## Accessing the Platform

Once both services are running:

### Frontend (User Interface)
**URL**: http://localhost:3000

**Available Pages**:
- Home: http://localhost:3000
- Assets: http://localhost:3000/assets
- Governance: http://localhost:3000/governance
- Market: http://localhost:3000/market
- Portfolio: http://localhost:3000/portfolio
- Profile: http://localhost:3000/profile

### Backend (API)
**URL**: http://localhost:8080

**Health Check**: http://localhost:8080/health

**API Endpoints**:
- Users: http://localhost:8080/api/users
- Assets: http://localhost:8080/api/assets
- Market: http://localhost:8080/api/market
- Governance: http://localhost:8080/api/proposals

---

## Testing the Platform

### 1. Test Backend API

```powershell
# Health check
curl http://localhost:8080/health

# Should return:
# {"status":"healthy","database":"connected","version":"1.0.0"}
```

### 2. Test Frontend

1. Open browser: http://localhost:3000
2. You should see the home page
3. Click "Assets" in navigation
4. Browse available assets
5. Try connecting a Solana wallet (Phantom/Solflare)

### 3. Test Database

```powershell
# Connect to database
psql -U postgres -d co_ownership_marketplace

# List tables
\dt

# Check users
SELECT * FROM users LIMIT 5;

# Exit
\q
```

---

## Common Issues

### Issue: "cargo: command not found"
**Solution**: Install Rust from https://rustup.rs/ and restart terminal

### Issue: "node: command not found"
**Solution**: Install Node.js from https://nodejs.org/ and restart terminal

### Issue: "psql: command not found"
**Solution**: Install PostgreSQL and add to PATH

### Issue: Backend won't start - "database connection error"
**Solution**:
```powershell
# Check PostgreSQL is running
pg_isready -U postgres

# Create database
cd backend
sqlx database create
sqlx migrate run
```

### Issue: Frontend shows "Cannot connect to API"
**Solution**:
- Make sure backend is running on port 8080
- Check `frontend/.env.local` has correct API URL
- Restart both services

### Issue: Port already in use
**Solution**:
```powershell
# Find process using port 8080 (backend)
netstat -ano | findstr :8080

# Find process using port 3000 (frontend)
netstat -ano | findstr :3000

# Kill process (replace PID with actual process ID)
taskkill /PID <PID> /F
```

---

## Stopping the Platform

### Option 1: Close Terminal Windows
Simply close the two terminal windows that were opened

### Option 2: Press Ctrl+C
In each terminal window, press `Ctrl+C` to stop the service

### Option 3: Kill Processes
```powershell
# Find and kill backend
Get-Process | Where-Object {$_.ProcessName -like "*cargo*"} | Stop-Process

# Find and kill frontend
Get-Process | Where-Object {$_.ProcessName -like "*node*"} | Stop-Process
```

---

## Development Tips

### Hot Reload

**Backend**: Use cargo-watch for auto-reload
```powershell
cargo install cargo-watch
cd backend
cargo watch -x run
```

**Frontend**: Already has hot reload with `npm run dev`
- Just save your files and changes appear automatically

### View Logs

**Backend Logs**: Appear in the backend terminal window

**Frontend Logs**: 
- Terminal: Build logs
- Browser Console (F12): Runtime logs

### Database Changes

```powershell
# Create new migration
cd backend
sqlx migrate add my_migration_name

# Edit the generated SQL file in migrations/

# Apply migration
sqlx migrate run
```

---

## What's Running?

When you start the platform, here's what happens:

### Backend (Port 8080)
- REST API server
- Database connections
- Authentication & authorization
- Business logic
- Blockchain integrations

### Frontend (Port 3000)
- Next.js development server
- React components
- Wallet integration
- User interface

### Database (Port 5432)
- PostgreSQL server
- Stores all application data
- Users, assets, transactions, etc.

---

## Next Steps

1. ✅ Start the platform using `.\start-platform.ps1`
2. ✅ Open http://localhost:3000 in your browser
3. ✅ Explore the user interface
4. ⏳ Connect a Solana wallet (Phantom or Solflare)
5. ⏳ Test user registration
6. ⏳ Browse assets
7. ⏳ Test governance features

---

## Need Help?

### Documentation
- **Full Startup Guide**: `PLATFORM_STARTUP_GUIDE.md`
- **System Test Report**: `COMPREHENSIVE_SYSTEM_TEST_REPORT.md`
- **Backend Deployment**: `docs/BACKEND_DEPLOYMENT_GUIDE.md`
- **Frontend Deployment**: `docs/FRONTEND_DEPLOYMENT_GUIDE.md`

### Scripts
- **Start Platform**: `.\start-platform.ps1`
- **Check Status**: `.\check-platform-status.ps1`

### Quick Commands
```powershell
# Check if services are running
.\check-platform-status.ps1

# Start everything
.\start-platform.ps1

# View backend logs
cd backend && cargo run

# View frontend logs
cd frontend && npm run dev

# Reset database
cd backend && sqlx database drop && sqlx database create && sqlx migrate run
```

---

**Platform is ready to run!** 🚀

Just execute `.\start-platform.ps1` and choose option 3 to get started.
