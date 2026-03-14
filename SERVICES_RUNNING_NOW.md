# Services Running - Status Report

**Date:** February 22, 2026  
**Status:** ✅ ALL SERVICES RUNNING

---

## Running Services

### 1. Backend API ✅
- **Port:** 8083
- **URL:** http://localhost:8083
- **Process:** backend.exe (PID: 22984)
- **Status:** Running
- **Config:** `.env` file

### 2. Frontend Application ✅
- **Port:** 3000
- **URL:** http://localhost:3000
- **Process:** node.exe
- **Status:** Running
- **Config:** `frontend/.env.local`

### 3. PostgreSQL Database ✅
- **Port:** 5432
- **Host:** localhost
- **Database:** co_ownership_marketplace
- **User:** postgres
- **Status:** Running

---

## Quick Access URLs

| Service | URL | Description |
|---------|-----|-------------|
| Frontend | http://localhost:3000 | Main application |
| Backend API | http://localhost:8083 | REST API |
| PostgreSQL | localhost:5432 | Database |

---

## How Services Were Started

Services were started using: `.\start-services-auto.ps1`

This script:
1. Created environment configuration files
2. Started Backend in a new PowerShell window
3. Started Frontend in a new PowerShell window

---

## Managing Services

### Check Status
```powershell
.\check-status.ps1
```

### Stop All Services
```powershell
.\stop-all-services.ps1
```

Or manually:
1. Close the Backend PowerShell window (or press Ctrl+C)
2. Close the Frontend PowerShell window (or press Ctrl+C)
3. Stop PostgreSQL if needed

### Restart Services
```powershell
.\start-services-auto.ps1
```

---

## Testing the Platform

### 1. Test Frontend
Open in browser: http://localhost:3000

Expected: Landing page loads with navigation

### 2. Test Backend API
```powershell
# Test root endpoint
curl http://localhost:8083/ -UseBasicParsing

# Test health endpoint (if available)
curl http://localhost:8083/health -UseBasicParsing

# Test API endpoints
curl http://localhost:8083/api/assets -UseBasicParsing
```

### 3. Test Database Connection
```powershell
# Using psql (if installed)
psql -U postgres -d co_ownership_marketplace -c "SELECT version();"
```

---

## Port Configuration

The backend is configured to use port **8083** (not 8080) because:
- Port 8080 is used by PostgreSQL's httpd web interface
- Configuration is in `.env` file: `SERVER_PORT=8083`

If you need to change the port:
1. Edit `.env` file
2. Change `SERVER_PORT=8083` to desired port
3. Restart backend

---

## Next Steps

1. ✅ Services are running
2. ⏭️ Open http://localhost:3000 in your browser
3. ⏭️ Test wallet connection
4. ⏭️ Test user registration
5. ⏭️ Test asset browsing

---

## Troubleshooting

### Backend not responding
- Check if backend window is still open
- Look for errors in backend terminal
- Verify PostgreSQL is running
- Check `.env` configuration

### Frontend not loading
- Check if frontend window is still open
- Look for errors in frontend terminal
- Verify `frontend/.env.local` exists
- Try: `cd frontend && npm install && npm run dev`

### Database connection errors
- Verify PostgreSQL is running: `pg_isready -U postgres`
- Check DATABASE_URL in `.env`
- Verify database exists: `psql -U postgres -l`

---

## Scripts Available

| Script | Purpose |
|--------|---------|
| `start-services-auto.ps1` | Start backend and frontend |
| `check-status.ps1` | Check if services are running |
| `stop-all-services.ps1` | Stop all services |
| `start-platform.ps1` | Interactive startup menu |

---

**All services are running successfully!** 🚀

You can now access the platform at http://localhost:3000
