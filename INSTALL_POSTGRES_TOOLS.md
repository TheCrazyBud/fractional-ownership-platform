# Install PostgreSQL Tools on D Drive

## Quick Installation Guide

### Option 1: PostgreSQL Command Line Tools (Recommended - Smallest)

1. **Download PostgreSQL Binaries**
   - Visit: https://www.enterprisedb.com/download-postgresql-binaries
   - Select: PostgreSQL 16.x for Windows x86-64
   - Download the ZIP file (portable version)

2. **Extract to D Drive**
   ```powershell
   # Extract the downloaded ZIP to D:\PostgreSQL
   # The psql.exe will be in D:\PostgreSQL\pgsql\bin\
   ```

3. **Add to PATH (Temporary)**
   ```powershell
   $env:PATH += ";D:\PostgreSQL\pgsql\bin"
   ```

4. **Test Installation**
   ```powershell
   psql --version
   ```

5. **Seed Database**
   ```powershell
   $env:PGPASSWORD = "postgres"
   psql -h localhost -p 5432 -U postgres -d co_ownership_marketplace -f scripts/seed_test_data.sql
   ```

### Option 2: Full PostgreSQL Installation

1. **Download Installer**
   - Visit: https://www.postgresql.org/download/windows/
   - Download PostgreSQL 16 installer

2. **Run Installer**
   - Choose installation directory: `D:\PostgreSQL\16`
   - Select only "Command Line Tools" component
   - Skip database server installation (already running)

3. **Add to PATH**
   ```powershell
   $env:PATH += ";D:\PostgreSQL\16\bin"
   ```

4. **Seed Database** (same as above)

### Option 3: Portable pgAdmin (GUI Tool - Easiest)

1. **Download pgAdmin**
   - Visit: https://www.pgadmin.org/download/pgadmin-4-windows/
   - Download portable version if available, or installer

2. **Install to D Drive**
   - Choose: `D:\pgAdmin4`

3. **Connect to Database**
   - Host: localhost
   - Port: 5432
   - Database: co_ownership_marketplace
   - Username: postgres
   - Password: postgres

4. **Execute SQL Script**
   - Open Query Tool
   - Load file: `scripts/seed_test_data.sql`
   - Execute (F5)

### Option 4: DBeaver (Universal Database Tool)

1. **Download DBeaver Community**
   - Visit: https://dbeaver.io/download/
   - Download Windows installer or portable version

2. **Install to D Drive**
   - Choose: `D:\DBeaver`

3. **Create Connection**
   - Database: PostgreSQL
   - Host: localhost
   - Port: 5432
   - Database: co_ownership_marketplace
   - Username: postgres
   - Password: postgres

4. **Execute SQL Script**
   - Right-click database → SQL Editor → Open SQL Script
   - Select: `scripts/seed_test_data.sql`
   - Execute (Ctrl+Enter)

---

## Quick Download Links

### Command Line Tools (Smallest - ~50MB)
```
https://www.enterprisedb.com/download-postgresql-binaries
```

### pgAdmin (GUI - ~150MB)
```
https://www.pgadmin.org/download/
```

### DBeaver (Universal - ~100MB)
```
https://dbeaver.io/download/
```

---

## After Installation

Once you have psql installed, run:

```powershell
# Set password environment variable
$env:PGPASSWORD = "postgres"

# Seed the database
psql -h localhost -p 5432 -U postgres -d co_ownership_marketplace -f scripts/seed_test_data.sql

# Run E2E tests
./comprehensive_e2e_test.ps1
```

---

## Alternative: Manual SQL Execution

If you don't want to install anything:

1. **Copy SQL to Clipboard**
   ```powershell
   Get-Content scripts/seed_test_data.sql | Set-Clipboard
   ```

2. **Use any SQL client you already have**
   - Connect to localhost:5432
   - Paste and execute the SQL

---

## Verification

After seeding, verify the data:

```powershell
# Check if backend can see the data
Invoke-RestMethod -Uri "http://localhost:8082/api/assets"
```

You should see 3 test assets returned.
