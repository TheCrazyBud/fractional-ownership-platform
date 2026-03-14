#!/bin/bash

# PostgreSQL Backup Script
# Performs full database backup with WAL archiving support

set -euo pipefail

# Configuration
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CONFIG_FILE="${SCRIPT_DIR}/backup_config.yaml"
BACKUP_DIR="${BACKUP_DIR:-/var/backups/postgresql}"
S3_BUCKET="${S3_BUCKET:-co-ownership-backups}"
S3_PREFIX="database/postgresql"
TIMESTAMP=$(date +%Y%m%d_%H%M%S)
BACKUP_NAME="backup_${TIMESTAMP}"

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
LOG_FILE="${BACKUP_DIR}/logs/backup_${TIMESTAMP}.log"
mkdir -p "$(dirname "$LOG_FILE")"

log() {
    echo "[$(date +'%Y-%m-%d %H:%M:%S')] $*" | tee -a "$LOG_FILE"
}

error() {
    echo "[$(date +'%Y-%m-%d %H:%M:%S')] ERROR: $*" | tee -a "$LOG_FILE" >&2
}

# Send metrics to CloudWatch
send_metric() {
    local metric_name=$1
    local value=$2
    local unit=${3:-None}
    
    aws cloudwatch put-metric-data \
        --namespace "CoOwnership/Backups" \
        --metric-name "$metric_name" \
        --value "$value" \
        --unit "$unit" \
        --dimensions Service=PostgreSQL,Environment=Production \
        --region us-east-1 || true
}

# Send metrics to Datadog
send_datadog_metric() {
    local metric_name=$1
    local value=$2
    local tags=$3
    
    if [ -n "${DD_API_KEY:-}" ]; then
        curl -X POST "https://api.datadoghq.com/api/v1/series" \
            -H "Content-Type: application/json" \
            -H "DD-API-KEY: ${DD_API_KEY}" \
            -d "{
                \"series\": [{
                    \"metric\": \"coownership.backup.${metric_name}\",
                    \"points\": [[$(date +%s), ${value}]],
                    \"type\": \"gauge\",
                    \"tags\": [${tags}]
                }]
            }" || true
    fi
}

# Check prerequisites
check_prerequisites() {
    log "Checking prerequisites..."
    
    # Check if pg_dump is available
    if ! command -v pg_dump &> /dev/null; then
        error "pg_dump not found. Please install PostgreSQL client tools."
        exit 1
    fi
    
    # Check if AWS CLI is available
    if ! command -v aws &> /dev/null; then
        error "AWS CLI not found. Please install AWS CLI."
        exit 1
    fi
    
    # Check database connectivity
    if ! PGPASSWORD="$DB_PASSWORD" psql -h "$DB_HOST" -p "$DB_PORT" -U "$DB_USER" -d "$DB_NAME" -c "SELECT 1" &> /dev/null; then
        error "Cannot connect to database"
        exit 1
    fi
    
    # Create backup directory
    mkdir -p "$BACKUP_DIR"
    
    log "Prerequisites check passed"
}

# Perform database backup
perform_backup() {
    log "Starting database backup: $BACKUP_NAME"
    
    local backup_file="${BACKUP_DIR}/${BACKUP_NAME}.sql"
    local compressed_file="${backup_file}.gz"
    local start_time=$(date +%s)
    
    # Perform pg_dump
    log "Running pg_dump..."
    PGPASSWORD="$DB_PASSWORD" pg_dump \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d "$DB_NAME" \
        --format=custom \
        --compress=0 \
        --verbose \
        --file="$backup_file" 2>&1 | tee -a "$LOG_FILE"
    
    if [ ${PIPESTATUS[0]} -ne 0 ]; then
        error "pg_dump failed"
        send_metric "backup_success" 0
        exit 1
    fi
    
    # Compress backup
    log "Compressing backup..."
    gzip -6 "$backup_file"
    
    # Calculate checksum
    log "Calculating checksum..."
    local checksum=$(sha256sum "$compressed_file" | awk '{print $1}')
    echo "$checksum" > "${compressed_file}.sha256"
    
    # Get backup size
    local backup_size=$(stat -f%z "$compressed_file" 2>/dev/null || stat -c%s "$compressed_file")
    local backup_size_mb=$((backup_size / 1024 / 1024))
    
    local end_time=$(date +%s)
    local duration=$((end_time - start_time))
    
    log "Backup completed in ${duration}s, size: ${backup_size_mb}MB, checksum: $checksum"
    
    # Send metrics
    send_metric "backup_duration" "$duration" "Seconds"
    send_metric "backup_size" "$backup_size_mb" "Megabytes"
    send_datadog_metric "duration" "$duration" "\"service:postgresql\",\"env:production\""
    send_datadog_metric "size_mb" "$backup_size_mb" "\"service:postgresql\",\"env:production\""
    
    echo "$compressed_file"
}

# Upload to S3
upload_to_s3() {
    local backup_file=$1
    local checksum_file="${backup_file}.sha256"
    
    log "Uploading backup to S3..."
    
    # Upload backup file
    aws s3 cp "$backup_file" \
        "s3://${S3_BUCKET}/${S3_PREFIX}/${BACKUP_NAME}.sql.gz" \
        --storage-class STANDARD \
        --server-side-encryption AES256 \
        --region us-east-1
    
    # Upload checksum
    aws s3 cp "$checksum_file" \
        "s3://${S3_BUCKET}/${S3_PREFIX}/${BACKUP_NAME}.sql.gz.sha256" \
        --storage-class STANDARD \
        --server-side-encryption AES256 \
        --region us-east-1
    
    # Upload metadata
    local metadata_file="${BACKUP_DIR}/${BACKUP_NAME}_metadata.json"
    cat > "$metadata_file" <<EOF
{
    "backup_name": "${BACKUP_NAME}",
    "timestamp": "${TIMESTAMP}",
    "database": "${DB_NAME}",
    "host": "${DB_HOST}",
    "size_bytes": $(stat -f%z "$backup_file" 2>/dev/null || stat -c%s "$backup_file"),
    "checksum": "$(cat "$checksum_file")",
    "compression": "gzip",
    "format": "custom"
}
EOF
    
    aws s3 cp "$metadata_file" \
        "s3://${S3_BUCKET}/${S3_PREFIX}/${BACKUP_NAME}_metadata.json" \
        --storage-class STANDARD \
        --server-side-encryption AES256 \
        --region us-east-1
    
    log "Upload completed"
}

# Verify backup
verify_backup() {
    local backup_file=$1
    
    log "Verifying backup integrity..."
    
    # Verify checksum
    local stored_checksum=$(cat "${backup_file}.sha256")
    local calculated_checksum=$(sha256sum "$backup_file" | awk '{print $1}')
    
    if [ "$stored_checksum" != "$calculated_checksum" ]; then
        error "Checksum mismatch! Backup may be corrupted."
        send_metric "backup_success" 0
        exit 1
    fi
    
    # Test restore (to temporary location)
    log "Testing backup restore..."
    local test_db="test_restore_${TIMESTAMP}"
    
    PGPASSWORD="$DB_PASSWORD" createdb \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        "$test_db" || true
    
    gunzip -c "$backup_file" | PGPASSWORD="$DB_PASSWORD" pg_restore \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d "$test_db" \
        --no-owner \
        --no-acl \
        2>&1 | tee -a "$LOG_FILE"
    
    if [ ${PIPESTATUS[1]} -eq 0 ]; then
        log "Backup verification successful"
        send_metric "backup_success" 1
    else
        error "Backup verification failed"
        send_metric "backup_success" 0
        exit 1
    fi
    
    # Cleanup test database
    PGPASSWORD="$DB_PASSWORD" dropdb \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        "$test_db" || true
}

# Cleanup old backups
cleanup_old_backups() {
    log "Cleaning up old backups..."
    
    # Keep last 30 days of backups
    find "$BACKUP_DIR" -name "backup_*.sql.gz" -mtime +30 -delete
    find "$BACKUP_DIR" -name "backup_*.sha256" -mtime +30 -delete
    find "$BACKUP_DIR" -name "backup_*_metadata.json" -mtime +30 -delete
    
    # Cleanup old logs
    find "$BACKUP_DIR/logs" -name "backup_*.log" -mtime +90 -delete
    
    log "Cleanup completed"
}

# Main execution
main() {
    log "=== PostgreSQL Backup Started ==="
    
    check_prerequisites
    
    local backup_file=$(perform_backup)
    
    upload_to_s3 "$backup_file"
    
    verify_backup "$backup_file"
    
    cleanup_old_backups
    
    log "=== PostgreSQL Backup Completed Successfully ==="
    
    # Send success notification
    send_datadog_metric "success" 1 "\"service:postgresql\",\"env:production\""
}

# Run main function
main "$@"
