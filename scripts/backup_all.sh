#!/bin/bash

# Master Backup Script
# Runs all backup procedures

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
LOG_DIR="/var/log/backups"
TIMESTAMP=$(date +%Y%m%d_%H%M%S)
LOG_FILE="${LOG_DIR}/backup_all_${TIMESTAMP}.log"

mkdir -p "$LOG_DIR"

log() {
    echo "[$(date +'%Y-%m-%d %H:%M:%S')] $*" | tee -a "$LOG_FILE"
}

error() {
    echo "[$(date +'%Y-%m-%d %H:%M:%S')] ERROR: $*" | tee -a "$LOG_FILE" >&2
}

# Send notification
send_notification() {
    local status=$1
    local message=$2
    
    # Send to Slack (if configured)
    if [ -n "${SLACK_WEBHOOK_URL:-}" ]; then
        curl -X POST "$SLACK_WEBHOOK_URL" \
            -H "Content-Type: application/json" \
            -d "{
                \"text\": \"Backup ${status}: ${message}\",
                \"username\": \"Backup Bot\",
                \"icon_emoji\": \":floppy_disk:\"
            }" || true
    fi
    
    # Send to email (if configured)
    if [ -n "${BACKUP_EMAIL:-}" ]; then
        echo "$message" | mail -s "Backup ${status}" "$BACKUP_EMAIL" || true
    fi
}

# Run database backup
backup_database() {
    log "Starting database backup..."
    
    if bash "${PROJECT_ROOT}/backup/database/backup.sh" 2>&1 | tee -a "$LOG_FILE"; then
        log "✓ Database backup completed successfully"
        return 0
    else
        error "✗ Database backup failed"
        return 1
    fi
}

# Run IPFS pinning
backup_ipfs() {
    log "Starting IPFS document pinning..."
    
    if bash "${PROJECT_ROOT}/backup/ipfs/pin_documents.sh" 2>&1 | tee -a "$LOG_FILE"; then
        log "✓ IPFS pinning completed successfully"
        return 0
    else
        error "✗ IPFS pinning failed"
        return 1
    fi
}

# Backup configuration files
backup_config() {
    log "Starting configuration backup..."
    
    local config_backup_dir="/var/backups/config"
    local backup_file="${config_backup_dir}/config_${TIMESTAMP}.tar.gz"
    
    mkdir -p "$config_backup_dir"
    
    # Create tarball of configuration files
    tar -czf "$backup_file" \
        -C "$PROJECT_ROOT" \
        .env.example \
        docker-compose.yml \
        Cargo.toml \
        Anchor.toml \
        backup/ \
        scripts/ \
        monitoring/ \
        2>&1 | tee -a "$LOG_FILE"
    
    # Upload to S3
    aws s3 cp "$backup_file" \
        "s3://co-ownership-backups/config/config_${TIMESTAMP}.tar.gz" \
        --storage-class STANDARD \
        --server-side-encryption AES256 \
        --region us-east-1 \
        2>&1 | tee -a "$LOG_FILE"
    
    # Cleanup old local backups (keep last 7 days)
    find "$config_backup_dir" -name "config_*.tar.gz" -mtime +7 -delete
    
    log "✓ Configuration backup completed successfully"
    return 0
}

# Backup Solana program metadata
backup_programs() {
    log "Starting Solana program backup..."
    
    local program_backup_dir="/var/backups/programs"
    local backup_file="${program_backup_dir}/programs_${TIMESTAMP}.tar.gz"
    
    mkdir -p "$program_backup_dir"
    
    # Create tarball of program source and metadata
    tar -czf "$backup_file" \
        -C "$PROJECT_ROOT" \
        programs/ \
        Anchor.toml \
        2>&1 | tee -a "$LOG_FILE"
    
    # Create metadata file
    local metadata_file="${program_backup_dir}/programs_${TIMESTAMP}_metadata.json"
    cat > "$metadata_file" <<EOF
{
    "timestamp": "${TIMESTAMP}",
    "programs": [
        {
            "name": "ownership-token",
            "program_id": "$(solana-keygen pubkey programs/ownership-token/target/deploy/ownership_token-keypair.json 2>/dev/null || echo 'N/A')"
        },
        {
            "name": "escrow",
            "program_id": "$(solana-keygen pubkey programs/escrow/target/deploy/escrow-keypair.json 2>/dev/null || echo 'N/A')"
        },
        {
            "name": "governance",
            "program_id": "$(solana-keygen pubkey programs/governance/target/deploy/governance-keypair.json 2>/dev/null || echo 'N/A')"
        },
        {
            "name": "multisig",
            "program_id": "$(solana-keygen pubkey programs/multisig/target/deploy/multisig-keypair.json 2>/dev/null || echo 'N/A')"
        }
    ]
}
EOF
    
    # Upload to S3
    aws s3 cp "$backup_file" \
        "s3://co-ownership-backups/programs/programs_${TIMESTAMP}.tar.gz" \
        --storage-class STANDARD \
        --server-side-encryption AES256 \
        --region us-east-1 \
        2>&1 | tee -a "$LOG_FILE"
    
    aws s3 cp "$metadata_file" \
        "s3://co-ownership-backups/programs/programs_${TIMESTAMP}_metadata.json" \
        --storage-class STANDARD \
        --server-side-encryption AES256 \
        --region us-east-1 \
        2>&1 | tee -a "$LOG_FILE"
    
    # Cleanup old local backups
    find "$program_backup_dir" -name "programs_*.tar.gz" -mtime +7 -delete
    find "$program_backup_dir" -name "programs_*_metadata.json" -mtime +7 -delete
    
    log "✓ Solana program backup completed successfully"
    return 0
}

# Generate backup report
generate_report() {
    log "Generating backup report..."
    
    local report_file="${LOG_DIR}/backup_report_${TIMESTAMP}.txt"
    
    cat > "$report_file" <<EOF
Backup Report
=============
Date: $(date)
Status: $1

Components:
-----------
Database: $2
IPFS: $3
Configuration: $4
Programs: $5

Backup Locations:
-----------------
- Database: s3://co-ownership-backups/database/postgresql/
- IPFS Pins: Multiple pinning services (Pinata, Filebase, Web3.Storage)
- Configuration: s3://co-ownership-backups/config/
- Programs: s3://co-ownership-backups/programs/

Next Backup: $(date -d 'tomorrow 3:00' +'%Y-%m-%d %H:%M:%S')

Log File: $LOG_FILE
EOF
    
    cat "$report_file"
    
    # Upload report to S3
    aws s3 cp "$report_file" \
        "s3://co-ownership-backups/reports/backup_report_${TIMESTAMP}.txt" \
        --storage-class STANDARD \
        --server-side-encryption AES256 \
        --region us-east-1 || true
}

# Main execution
main() {
    log "=== Master Backup Process Started ==="
    
    local db_status="PENDING"
    local ipfs_status="PENDING"
    local config_status="PENDING"
    local programs_status="PENDING"
    local overall_status="SUCCESS"
    
    # Run database backup
    if backup_database; then
        db_status="SUCCESS"
    else
        db_status="FAILED"
        overall_status="FAILED"
    fi
    
    # Run IPFS pinning
    if backup_ipfs; then
        ipfs_status="SUCCESS"
    else
        ipfs_status="FAILED"
        overall_status="PARTIAL"
    fi
    
    # Run configuration backup
    if backup_config; then
        config_status="SUCCESS"
    else
        config_status="FAILED"
        overall_status="PARTIAL"
    fi
    
    # Run program backup
    if backup_programs; then
        programs_status="SUCCESS"
    else
        programs_status="FAILED"
        overall_status="PARTIAL"
    fi
    
    # Generate report
    generate_report "$overall_status" "$db_status" "$ipfs_status" "$config_status" "$programs_status"
    
    # Send notification
    if [ "$overall_status" = "SUCCESS" ]; then
        send_notification "SUCCESS" "All backup components completed successfully"
        log "=== Master Backup Process Completed Successfully ==="
        exit 0
    elif [ "$overall_status" = "PARTIAL" ]; then
        send_notification "PARTIAL" "Some backup components failed. Check logs for details."
        log "=== Master Backup Process Completed with Warnings ==="
        exit 1
    else
        send_notification "FAILED" "Critical backup components failed. Immediate attention required!"
        error "=== Master Backup Process Failed ==="
        exit 2
    fi
}

# Run main function
main "$@"
