#!/bin/bash

# PostgreSQL Restore Script
# Restores database from backup with point-in-time recovery support

set -euo pipefail

# Configuration
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BACKUP_DIR="${BACKUP_DIR:-/var/backups/postgresql}"
S3_BUCKET="${S3_BUCKET:-co-ownership-backups}"
S3_PREFIX="database/postgresql"
RESTORE_DIR="${RESTORE_DIR:-/var/restore/postgresql}"

# Load environment variables
if [ -f "${SCRIPT_DIR}/../../.env" ]; then
    source "${SCRIPT_DIR}/../../.env"
fi

# Database connection parameters
DB_HOST="${DB_HOST:-localhost}"
DB_PORT="${DB_PORT:-5432}"
DB_NAME="${DB_NAME:-co_ownership_marketplace}"
DB_USER="${DB_BACKUP_USER:-postgres}"
DB_PASSWORD="${DB_BACKUP_PASSWORD}"

# Logging
TIMESTAMP=$(date +%Y%m%d_%H%M%S)
LOG_FILE="${RESTORE_DIR}/logs/restore_${TIMESTAMP}.log"
mkdir -p "$(dirname "$LOG_FILE")"

log() {
    echo "[$(date +'%Y-%m-%d %H:%M:%S')] $*" | tee -a "$LOG_FILE"
}

error() {
    echo "[$(date +'%Y-%m-%d %H:%M:%S')] ERROR: $*" | tee -a "$LOG_FILE" >&2
}

# Usage information
usage() {
    cat <<EOF
Usage: $0 [OPTIONS]

Restore PostgreSQL database from backup.

OPTIONS:
    -b, --backup NAME       Backup name to restore (e.g., backup_20240101_030000)
    -l, --list              List available backups
    -t, --time TIMESTAMP    Point-in-time recovery to specific timestamp (YYYY-MM-DD HH:MM:SS)
    -d, --database NAME     Target database name (default: co_ownership_marketplace)
    -v, --verify            Verify backup before restore
    -h, --help              Show this help message

EXAMPLES:
    # List available backups
    $0 --list

    # Restore latest backup
    $0 --backup backup_20240101_030000

    # Point-in-time recovery
    $0 --backup backup_20240101_030000 --time "2024-01-01 12:00:00"

    # Restore to different database
    $0 --backup backup_20240101_030000 --database test_db

EOF
    exit 1
}

# List available backups
list_backups() {
    log "Listing available backups from S3..."
    
    echo "Available backups:"
    echo "=================="
    
    aws s3 ls "s3://${S3_BUCKET}/${S3_PREFIX}/" \
        --region us-east-1 | \
        grep "backup_.*\.sql\.gz$" | \
        awk '{print $4}' | \
        sed 's/.sql.gz$//' | \
        sort -r | \
        head -30
    
    echo ""
    echo "To restore a backup, use: $0 --backup <backup_name>"
}

# Download backup from S3
download_backup() {
    local backup_name=$1
    local backup_file="${RESTORE_DIR}/${backup_name}.sql.gz"
    local checksum_file="${backup_file}.sha256"
    local metadata_file="${RESTORE_DIR}/${backup_name}_metadata.json"
    
    log "Downloading backup from S3: $backup_name"
    
    mkdir -p "$RESTORE_DIR"
    
    # Download backup file
    aws s3 cp \
        "s3://${S3_BUCKET}/${S3_PREFIX}/${backup_name}.sql.gz" \
        "$backup_file" \
        --region us-east-1
    
    # Download checksum
    aws s3 cp \
        "s3://${S3_BUCKET}/${S3_PREFIX}/${backup_name}.sql.gz.sha256" \
        "$checksum_file" \
        --region us-east-1
    
    # Download metadata
    aws s3 cp \
        "s3://${S3_BUCKET}/${S3_PREFIX}/${backup_name}_metadata.json" \
        "$metadata_file" \
        --region us-east-1 || true
    
    log "Download completed"
    echo "$backup_file"
}

# Verify backup integrity
verify_backup() {
    local backup_file=$1
    local checksum_file="${backup_file}.sha256"
    
    log "Verifying backup integrity..."
    
    if [ ! -f "$checksum_file" ]; then
        error "Checksum file not found: $checksum_file"
        exit 1
    fi
    
    local stored_checksum=$(cat "$checksum_file")
    local calculated_checksum=$(sha256sum "$backup_file" | awk '{print $1}')
    
    if [ "$stored_checksum" != "$calculated_checksum" ]; then
        error "Checksum mismatch! Backup may be corrupted."
        error "Expected: $stored_checksum"
        error "Got: $calculated_checksum"
        exit 1
    fi
    
    log "Backup integrity verified successfully"
}

# Create database if not exists
create_database() {
    local db_name=$1
    
    log "Creating database: $db_name"
    
    # Check if database exists
    local db_exists=$(PGPASSWORD="$DB_PASSWORD" psql \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d postgres \
        -tAc "SELECT 1 FROM pg_database WHERE datname='$db_name'")
    
    if [ "$db_exists" = "1" ]; then
        log "Database already exists: $db_name"
        read -p "Do you want to drop and recreate it? (yes/no): " confirm
        if [ "$confirm" = "yes" ]; then
            log "Dropping existing database..."
            PGPASSWORD="$DB_PASSWORD" dropdb \
                -h "$DB_HOST" \
                -p "$DB_PORT" \
                -U "$DB_USER" \
                "$db_name"
        else
            error "Restore cancelled by user"
            exit 1
        fi
    fi
    
    # Create database
    PGPASSWORD="$DB_PASSWORD" createdb \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        "$db_name"
    
    log "Database created successfully"
}

# Restore database
restore_database() {
    local backup_file=$1
    local db_name=$2
    
    log "Restoring database from backup..."
    log "Backup file: $backup_file"
    log "Target database: $db_name"
    
    local start_time=$(date +%s)
    
    # Restore using pg_restore
    gunzip -c "$backup_file" | PGPASSWORD="$DB_PASSWORD" pg_restore \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d "$db_name" \
        --no-owner \
        --no-acl \
        --verbose \
        --jobs=4 \
        2>&1 | tee -a "$LOG_FILE"
    
    if [ ${PIPESTATUS[1]} -ne 0 ]; then
        error "Database restore failed"
        exit 1
    fi
    
    local end_time=$(date +%s)
    local duration=$((end_time - start_time))
    
    log "Database restored successfully in ${duration}s"
}

# Point-in-time recovery
pitr_restore() {
    local backup_file=$1
    local target_time=$2
    local db_name=$3
    
    log "Performing point-in-time recovery to: $target_time"
    
    # First restore the base backup
    restore_database "$backup_file" "$db_name"
    
    # Download and apply WAL files
    log "Applying WAL files for point-in-time recovery..."
    
    local wal_dir="${RESTORE_DIR}/wal"
    mkdir -p "$wal_dir"
    
    # Download WAL files from S3
    aws s3 sync \
        "s3://${S3_BUCKET}/database/wal/" \
        "$wal_dir" \
        --region us-east-1
    
    # Create recovery configuration
    local recovery_conf="${RESTORE_DIR}/recovery.conf"
    cat > "$recovery_conf" <<EOF
restore_command = 'cp ${wal_dir}/%f %p'
recovery_target_time = '${target_time}'
recovery_target_action = 'promote'
EOF
    
    # Stop database
    log "Stopping database for recovery..."
    PGPASSWORD="$DB_PASSWORD" psql \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d postgres \
        -c "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname='$db_name';"
    
    # Copy recovery configuration
    # Note: This assumes you have access to the PostgreSQL data directory
    # In production, this would be handled by the database administrator
    log "Recovery configuration created at: $recovery_conf"
    log "Please copy this file to the PostgreSQL data directory and restart the database"
    
    log "Point-in-time recovery setup completed"
}

# Verify restored database
verify_restore() {
    local db_name=$1
    
    log "Verifying restored database..."
    
    # Check database connectivity
    if ! PGPASSWORD="$DB_PASSWORD" psql \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d "$db_name" \
        -c "SELECT 1" &> /dev/null; then
        error "Cannot connect to restored database"
        exit 1
    fi
    
    # Check table count
    local table_count=$(PGPASSWORD="$DB_PASSWORD" psql \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d "$db_name" \
        -tAc "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema='public'")
    
    log "Table count: $table_count"
    
    # Check for critical tables
    local critical_tables=("users" "assets" "payments" "proposals" "ownership_records")
    for table in "${critical_tables[@]}"; do
        local exists=$(PGPASSWORD="$DB_PASSWORD" psql \
            -h "$DB_HOST" \
            -p "$DB_PORT" \
            -U "$DB_USER" \
            -d "$db_name" \
            -tAc "SELECT 1 FROM information_schema.tables WHERE table_name='$table'")
        
        if [ "$exists" != "1" ]; then
            error "Critical table missing: $table"
            exit 1
        fi
        
        log "✓ Table exists: $table"
    done
    
    # Run database integrity checks
    log "Running integrity checks..."
    PGPASSWORD="$DB_PASSWORD" psql \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d "$db_name" \
        -c "ANALYZE;" \
        2>&1 | tee -a "$LOG_FILE"
    
    log "Database verification completed successfully"
}

# Main execution
main() {
    local backup_name=""
    local target_time=""
    local target_db="$DB_NAME"
    local verify_only=false
    local list_only=false
    
    # Parse arguments
    while [[ $# -gt 0 ]]; do
        case $1 in
            -b|--backup)
                backup_name="$2"
                shift 2
                ;;
            -l|--list)
                list_only=true
                shift
                ;;
            -t|--time)
                target_time="$2"
                shift 2
                ;;
            -d|--database)
                target_db="$2"
                shift 2
                ;;
            -v|--verify)
                verify_only=true
                shift
                ;;
            -h|--help)
                usage
                ;;
            *)
                error "Unknown option: $1"
                usage
                ;;
        esac
    done
    
    # Handle list command
    if [ "$list_only" = true ]; then
        list_backups
        exit 0
    fi
    
    # Validate backup name
    if [ -z "$backup_name" ]; then
        error "Backup name is required"
        usage
    fi
    
    log "=== PostgreSQL Restore Started ==="
    log "Backup: $backup_name"
    log "Target database: $target_db"
    
    # Download backup
    local backup_file=$(download_backup "$backup_name")
    
    # Verify backup
    verify_backup "$backup_file"
    
    if [ "$verify_only" = true ]; then
        log "Verification completed. Exiting without restore."
        exit 0
    fi
    
    # Confirm restore
    echo ""
    echo "WARNING: This will restore the database to the selected backup."
    echo "Backup: $backup_name"
    echo "Target database: $target_db"
    if [ -n "$target_time" ]; then
        echo "Point-in-time: $target_time"
    fi
    echo ""
    read -p "Are you sure you want to continue? (yes/no): " confirm
    
    if [ "$confirm" != "yes" ]; then
        log "Restore cancelled by user"
        exit 0
    fi
    
    # Create database
    create_database "$target_db"
    
    # Perform restore
    if [ -n "$target_time" ]; then
        pitr_restore "$backup_file" "$target_time" "$target_db"
    else
        restore_database "$backup_file" "$target_db"
    fi
    
    # Verify restore
    verify_restore "$target_db"
    
    log "=== PostgreSQL Restore Completed Successfully ==="
}

# Run main function
main "$@"
