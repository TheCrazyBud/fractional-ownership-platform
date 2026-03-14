# Database Migration Script for Co-Ownership Marketplace (PowerShell)
# This script handles database creation and migration execution

param(
    [Parameter(Position=0)]
    [ValidateSet('create', 'run', 'status', 'revert', 'reset', 'setup')]
    [string]$Command = 'run'
)

# Colors for output
function Write-Success { Write-Host $args -ForegroundColor Green }
function Write-Error { Write-Host $args -ForegroundColor Red }
function Write-Warning { Write-Host $args -ForegroundColor Yellow }
function Write-Info { Write-Host $args -ForegroundColor Cyan }

# Load environment variables from .env file
function Load-EnvFile {
    if (Test-Path .env) {
        Get-Content .env | ForEach-Object {
            if ($_ -match '^([^#][^=]+)=(.*)$') {
                $name = $matches[1].Trim()
                $value = $matches[2].Trim()
                [Environment]::SetEnvironmentVariable($name, $value, 'Process')
            }
        }
        Write-Success "✓ Environment variables loaded from .env"
    } else {
        Write-Error "Error: .env file not found"
        Write-Host "Please copy .env.example to .env and configure your database settings"
        exit 1
    }
}

# Check if DATABASE_URL is set
function Test-DatabaseUrl {
    $dbUrl = [Environment]::GetEnvironmentVariable('DATABASE_URL', 'Process')
    if ([string]::IsNullOrEmpty($dbUrl)) {
        Write-Error "Error: DATABASE_URL not set in .env"
        exit 1
    }
    return $dbUrl
}

# Check if PostgreSQL is accessible
function Test-PostgresConnection {
    Write-Warning "Checking PostgreSQL connection..."
    $dbUrl = Test-DatabaseUrl
    
    try {
        # Try to connect using psql if available
        $result = psql $dbUrl -c '\q' 2>&1
        if ($LASTEXITCODE -eq 0) {
            Write-Success "✓ PostgreSQL is running"
            return $true
        }
    } catch {
        Write-Error "✗ Cannot connect to PostgreSQL"
        Write-Host "Please ensure PostgreSQL is running and DATABASE_URL is correct"
        return $false
    }
}

# Create database
function New-Database {
    Write-Warning "Creating database..."
    Push-Location backend
    try {
        sqlx database create 2>&1 | Out-Null
        if ($LASTEXITCODE -eq 0) {
            Write-Success "✓ Database created successfully"
        } else {
            Write-Warning "Database already exists or creation failed"
        }
    } finally {
        Pop-Location
    }
}

# Run migrations
function Invoke-Migrations {
    Write-Warning "Running migrations..."
    Push-Location backend
    try {
        sqlx migrate run
        if ($LASTEXITCODE -eq 0) {
            Write-Success "✓ Migrations completed successfully"
        } else {
            Write-Error "✗ Migration failed"
            exit 1
        }
    } finally {
        Pop-Location
    }
}

# Check migration status
function Get-MigrationStatus {
    Write-Warning "Checking migration status..."
    Push-Location backend
    try {
        sqlx migrate info
    } finally {
        Pop-Location
    }
}

# Revert last migration
function Undo-Migration {
    Write-Warning "Reverting last migration..."
    Push-Location backend
    try {
        sqlx migrate revert
        if ($LASTEXITCODE -eq 0) {
            Write-Success "✓ Migration reverted successfully"
        } else {
            Write-Error "✗ Revert failed"
            exit 1
        }
    } finally {
        Pop-Location
    }
}

# Reset database
function Reset-Database {
    Write-Error "WARNING: This will drop and recreate the database!"
    $confirm = Read-Host "Are you sure? (yes/no)"
    
    if ($confirm -eq 'yes') {
        Write-Warning "Dropping database..."
        Push-Location backend
        try {
            sqlx database drop -y
            Write-Warning "Creating database..."
            sqlx database create
            Write-Warning "Running migrations..."
            sqlx migrate run
            Write-Success "✓ Database reset complete"
        } finally {
            Pop-Location
        }
    } else {
        Write-Host "Reset cancelled"
    }
}

# Main script
Write-Success "Co-Ownership Marketplace - Database Migration"
Write-Host "================================================"
Write-Host ""

# Load environment variables
Load-EnvFile

# Execute command
switch ($Command) {
    'create' {
        if (Test-PostgresConnection) { New-Database }
    }
    'run' {
        if (Test-PostgresConnection) { Invoke-Migrations }
    }
    'status' {
        if (Test-PostgresConnection) { Get-MigrationStatus }
    }
    'revert' {
        if (Test-PostgresConnection) { Undo-Migration }
    }
    'reset' {
        if (Test-PostgresConnection) { Reset-Database }
    }
    'setup' {
        if (Test-PostgresConnection) {
            New-Database
            Invoke-Migrations
            Get-MigrationStatus
        }
    }
}

Write-Host ""
Write-Success "Done!"
