#!/usr/bin/env pwsh
# Backup Verification Script

param(
    [switch]$RunBackup,
    [switch]$Detailed
)

$ErrorActionPreference = "Continue"

Write-Host "=== Co-Ownership Marketplace Backup Verification ===" -ForegroundColor Cyan
Write-Host ""

# Check environment file
Write-Host "Checking environment configuration..." -ForegroundColor Yellow

if (Test-Path ".env") {
    Write-Host "  [OK] .env file exists" -ForegroundColor Green
    
    $envContent = Get-Content ".env" -Raw
    
    # Check required variables
    if ($envContent -match "DATABASE_URL=") {
        Write-Host "  [OK] DATABASE_URL configured" -ForegroundColor Green
    } else {
        Write-Host "  [WARN] DATABASE_URL not configured" -ForegroundColor Yellow
    }
    
    if ($envContent -match "IPFS_API_URL=") {
        Write-Host "  [OK] IPFS_API_URL configured" -ForegroundColor Green
    } else {
        Write-Host "  [WARN] IPFS_API_URL not configured" -ForegroundColor Yellow
    }
} else {
    Write-Host "  [ERROR] .env file not found" -ForegroundColor Red
}

# Check backup scripts
Write-Host ""
Write-Host "Checking backup scripts..." -ForegroundColor Yellow

$scripts = @(
    "backup/database/backup.sh",
    "backup/database/restore.sh",
    "backup/ipfs/pin_documents.sh",
    "backup/ipfs/verify_pins.sh"
)

foreach ($script in $scripts) {
    if (Test-Path $script) {
        Write-Host "  [OK] $script" -ForegroundColor Green
    } else {
        Write-Host "  [MISSING] $script" -ForegroundColor Red
    }
}

# Check backup documentation
Write-Host ""
Write-Host "Checking backup documentation..." -ForegroundColor Yellow

$docs = @(
    "backup/README.md",
    "backup/SETUP_NOTES.md",
    "backup/docs/BACKUP_SCHEDULE.md",
    "backup/docs/RECOVERY_PROCEDURES.md"
)

foreach ($doc in $docs) {
    if (Test-Path $doc) {
        Write-Host "  [OK] $doc" -ForegroundColor Green
    } else {
        Write-Host "  [MISSING] $doc" -ForegroundColor Red
    }
}

# Check Git repository
Write-Host ""
Write-Host "Checking Git repository..." -ForegroundColor Yellow

if (Test-Path ".git") {
    Write-Host "  [OK] Git repository initialized" -ForegroundColor Green
    
    $remotes = git remote -v 2>&1
    if ($LASTEXITCODE -eq 0 -and $remotes) {
        Write-Host "  [OK] Git remote configured" -ForegroundColor Green
        
        $lastCommit = git log -1 --format="%cr" 2>&1
        if ($LASTEXITCODE -eq 0) {
            Write-Host "  Last commit: $lastCommit" -ForegroundColor Gray
        }
    } else {
        Write-Host "  [WARN] No Git remote configured" -ForegroundColor Yellow
    }
} else {
    Write-Host "  [ERROR] Not a Git repository" -ForegroundColor Red
}

# Check database connectivity
Write-Host ""
Write-Host "Checking database..." -ForegroundColor Yellow

if (Get-Command psql -ErrorAction SilentlyContinue) {
    Write-Host "  [OK] PostgreSQL client (psql) installed" -ForegroundColor Green
} else {
    Write-Host "  [WARN] PostgreSQL client (psql) not found" -ForegroundColor Yellow
    Write-Host "        Cannot test database connectivity" -ForegroundColor Gray
}

# Check AWS CLI
Write-Host ""
Write-Host "Checking AWS CLI..." -ForegroundColor Yellow

if (Get-Command aws -ErrorAction SilentlyContinue) {
    Write-Host "  [OK] AWS CLI installed" -ForegroundColor Green
    
    $identity = aws sts get-caller-identity 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "  [OK] AWS credentials configured" -ForegroundColor Green
    } else {
        Write-Host "  [WARN] AWS credentials not configured" -ForegroundColor Yellow
    }
} else {
    Write-Host "  [INFO] AWS CLI not installed (optional)" -ForegroundColor DarkGray
}

# Summary
Write-Host ""
Write-Host "=== Backup System Summary ===" -ForegroundColor Cyan
Write-Host ""
Write-Host "Your backup system is configured with:" -ForegroundColor White
Write-Host "  - Database backup scripts (PostgreSQL)" -ForegroundColor Gray
Write-Host "  - IPFS pinning scripts (multi-service redundancy)" -ForegroundColor Gray
Write-Host "  - Git version control" -ForegroundColor Gray
Write-Host ""
Write-Host "Next steps:" -ForegroundColor Yellow
Write-Host "  1. Configure backup credentials in .env" -ForegroundColor White
Write-Host "  2. Set up automated backup schedule" -ForegroundColor White
Write-Host "  3. Test backup and restore procedures" -ForegroundColor White
Write-Host "  4. Push code to remote Git repository" -ForegroundColor White
Write-Host ""
Write-Host "Documentation:" -ForegroundColor Yellow
Write-Host "  - backup/README.md" -ForegroundColor Gray
Write-Host "  - backup/SETUP_NOTES.md" -ForegroundColor Gray
Write-Host "  - backup/docs/RECOVERY_PROCEDURES.md" -ForegroundColor Gray
Write-Host ""

if ($RunBackup) {
    Write-Host "=== Running Manual Backup ===" -ForegroundColor Cyan
    Write-Host ""
    
    # Git snapshot
    Write-Host "Creating Git snapshot..." -ForegroundColor Yellow
    $timestamp = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
    git add -A 2>&1 | Out-Null
    git commit -m "Backup snapshot: $timestamp" 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) {
        Write-Host "  [OK] Git snapshot created" -ForegroundColor Green
    } else {
        Write-Host "  [INFO] No changes to commit" -ForegroundColor DarkGray
    }
    
    Write-Host ""
    Write-Host "To run database and IPFS backups, use bash:" -ForegroundColor Yellow
    Write-Host "  bash backup/database/backup.sh" -ForegroundColor Gray
    Write-Host "  bash backup/ipfs/verify_pins.sh" -ForegroundColor Gray
}
