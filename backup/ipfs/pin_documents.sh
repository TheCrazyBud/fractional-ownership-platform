#!/bin/bash

# IPFS Document Pinning Script
# Pins documents to multiple IPFS pinning services for redundancy

set -euo pipefail

# Configuration
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CONFIG_FILE="${SCRIPT_DIR}/pinning_config.yaml"
LOG_DIR="${LOG_DIR:-/var/log/ipfs-pinning}"
TIMESTAMP=$(date +%Y%m%d_%H%M%S)
LOG_FILE="${LOG_DIR}/pin_${TIMESTAMP}.log"

# Load environment variables
if [ -f "${SCRIPT_DIR}/../../.env" ]; then
    source "${SCRIPT_DIR}/../../.env"
fi

# Pinning service credentials
PINATA_API_KEY="${PINATA_API_KEY}"
PINATA_API_SECRET="${PINATA_API_SECRET}"
FILEBASE_API_KEY="${FILEBASE_API_KEY}"
FILEBASE_API_SECRET="${FILEBASE_API_SECRET}"
WEB3_STORAGE_TOKEN="${WEB3_STORAGE_TOKEN}"

# Database connection
DB_HOST="${DB_HOST:-localhost}"
DB_PORT="${DB_PORT:-5432}"
DB_NAME="${DB_NAME:-co_ownership_marketplace}"
DB_USER="${DB_USER:-postgres}"
DB_PASSWORD="${DB_PASSWORD}"

# Logging
mkdir -p "$LOG_DIR"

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
        --namespace "CoOwnership/IPFS" \
        --metric-name "$metric_name" \
        --value "$value" \
        --unit "$unit" \
        --dimensions Service=IPFS,Environment=Production \
        --region us-east-1 || true
}

# Pin to Pinata
pin_to_pinata() {
    local cid=$1
    local name=$2
    local metadata=$3
    
    log "Pinning to Pinata: $cid"
    
    local response=$(curl -s -X POST \
        "https://api.pinata.cloud/pinning/pinByHash" \
        -H "pinata_api_key: ${PINATA_API_KEY}" \
        -H "pinata_secret_api_key: ${PINATA_API_SECRET}" \
        -H "Content-Type: application/json" \
        -d "{
            \"hashToPin\": \"${cid}\",
            \"pinataMetadata\": {
                \"name\": \"${name}\",
                \"keyvalues\": ${metadata}
            },
            \"pinataOptions\": {
                \"hostNodes\": [\"/ip4/hostnode1.pinata.cloud/tcp/4001/ipfs/QmNode1\"]
            }
        }")
    
    if echo "$response" | jq -e '.error' > /dev/null 2>&1; then
        error "Pinata pinning failed: $(echo "$response" | jq -r '.error')"
        return 1
    fi
    
    log "Successfully pinned to Pinata"
    return 0
}

# Pin to Filebase
pin_to_filebase() {
    local cid=$1
    local name=$2
    
    log "Pinning to Filebase: $cid"
    
    local response=$(curl -s -X POST \
        "https://api.filebase.io/v1/ipfs/pins" \
        -H "Authorization: Bearer ${FILEBASE_API_KEY}" \
        -H "Content-Type: application/json" \
        -d "{
            \"cid\": \"${cid}\",
            \"name\": \"${name}\"
        }")
    
    if echo "$response" | jq -e '.error' > /dev/null 2>&1; then
        error "Filebase pinning failed: $(echo "$response" | jq -r '.error')"
        return 1
    fi
    
    log "Successfully pinned to Filebase"
    return 0
}

# Pin to Web3.Storage
pin_to_web3storage() {
    local cid=$1
    local name=$2
    
    log "Pinning to Web3.Storage: $cid"
    
    local response=$(curl -s -X POST \
        "https://api.web3.storage/pins" \
        -H "Authorization: Bearer ${WEB3_STORAGE_TOKEN}" \
        -H "Content-Type: application/json" \
        -d "{
            \"cid\": \"${cid}\",
            \"name\": \"${name}\"
        }")
    
    if echo "$response" | jq -e '.error' > /dev/null 2>&1; then
        error "Web3.Storage pinning failed: $(echo "$response" | jq -r '.error')"
        return 1
    fi
    
    log "Successfully pinned to Web3.Storage"
    return 0
}

# Get unpinned documents from database
get_unpinned_documents() {
    log "Fetching unpinned documents from database..."
    
    PGPASSWORD="$DB_PASSWORD" psql \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d "$DB_NAME" \
        -tAF'|' \
        -c "
            SELECT 
                id,
                ipfs_cid,
                document_type,
                file_name,
                created_at
            FROM asset_documents
            WHERE ipfs_cid IS NOT NULL
              AND (pinned_services IS NULL OR array_length(pinned_services, 1) < 3)
            ORDER BY created_at DESC
            LIMIT 100
        "
}

# Update pin status in database
update_pin_status() {
    local doc_id=$1
    local service=$2
    local status=$3
    
    PGPASSWORD="$DB_PASSWORD" psql \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d "$DB_NAME" \
        -c "
            UPDATE asset_documents
            SET 
                pinned_services = array_append(
                    COALESCE(pinned_services, ARRAY[]::text[]),
                    '${service}'
                ),
                last_pin_check = NOW(),
                pin_status = '${status}'
            WHERE id = '${doc_id}'
        " > /dev/null
}

# Pin document to all services
pin_document() {
    local doc_id=$1
    local cid=$2
    local doc_type=$3
    local file_name=$4
    
    log "Processing document: $file_name (CID: $cid)"
    
    local pin_name="co-ownership-${doc_type}-${doc_id}"
    local metadata="{\"document_id\": \"${doc_id}\", \"type\": \"${doc_type}\", \"environment\": \"production\"}"
    
    local success_count=0
    local total_services=3
    
    # Pin to Pinata
    if pin_to_pinata "$cid" "$pin_name" "$metadata"; then
        update_pin_status "$doc_id" "pinata" "pinned"
        ((success_count++))
    else
        update_pin_status "$doc_id" "pinata" "failed"
    fi
    
    # Pin to Filebase
    if pin_to_filebase "$cid" "$pin_name"; then
        update_pin_status "$doc_id" "filebase" "pinned"
        ((success_count++))
    else
        update_pin_status "$doc_id" "filebase" "failed"
    fi
    
    # Pin to Web3.Storage
    if pin_to_web3storage "$cid" "$pin_name"; then
        update_pin_status "$doc_id" "web3storage" "pinned"
        ((success_count++))
    else
        update_pin_status "$doc_id" "web3storage" "failed"
    fi
    
    # Send metrics
    send_metric "documents_pinned" 1
    send_metric "pin_success_rate" "$((success_count * 100 / total_services))" "Percent"
    
    if [ $success_count -ge 2 ]; then
        log "✓ Document pinned successfully to $success_count/$total_services services"
        return 0
    else
        error "✗ Document pinning failed (only $success_count/$total_services services succeeded)"
        return 1
    fi
}

# Verify existing pins
verify_pins() {
    log "Verifying existing pins..."
    
    local docs=$(PGPASSWORD="$DB_PASSWORD" psql \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d "$DB_NAME" \
        -tAF'|' \
        -c "
            SELECT 
                id,
                ipfs_cid,
                pinned_services
            FROM asset_documents
            WHERE ipfs_cid IS NOT NULL
              AND pin_status = 'pinned'
              AND last_pin_check < NOW() - INTERVAL '24 hours'
            LIMIT 50
        ")
    
    local verified=0
    local failed=0
    
    while IFS='|' read -r doc_id cid services; do
        log "Verifying CID: $cid"
        
        # Check Pinata
        if echo "$services" | grep -q "pinata"; then
            local pinata_status=$(curl -s \
                "https://api.pinata.cloud/data/pinList?hashContains=${cid}" \
                -H "pinata_api_key: ${PINATA_API_KEY}" \
                -H "pinata_secret_api_key: ${PINATA_API_SECRET}" | \
                jq -r '.rows[0].ipfs_pin_hash // "not_found"')
            
            if [ "$pinata_status" = "$cid" ]; then
                ((verified++))
            else
                ((failed++))
                log "Re-pinning to Pinata: $cid"
                pin_to_pinata "$cid" "co-ownership-repin-${doc_id}" "{}"
            fi
        fi
        
        # Update last check time
        PGPASSWORD="$DB_PASSWORD" psql \
            -h "$DB_HOST" \
            -p "$DB_PORT" \
            -U "$DB_USER" \
            -d "$DB_NAME" \
            -c "UPDATE asset_documents SET last_pin_check = NOW() WHERE id = '${doc_id}'" > /dev/null
        
    done <<< "$docs"
    
    log "Verification complete: $verified verified, $failed failed"
    send_metric "pins_verified" "$verified"
    send_metric "pins_failed_verification" "$failed"
}

# Backup pin list
backup_pin_list() {
    log "Backing up pin list..."
    
    local backup_file="${LOG_DIR}/pin_list_${TIMESTAMP}.json"
    
    # Export pin list from database
    PGPASSWORD="$DB_PASSWORD" psql \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d "$DB_NAME" \
        -c "
            COPY (
                SELECT json_agg(row_to_json(t))
                FROM (
                    SELECT 
                        id,
                        ipfs_cid,
                        document_type,
                        file_name,
                        pinned_services,
                        pin_status,
                        created_at,
                        last_pin_check
                    FROM asset_documents
                    WHERE ipfs_cid IS NOT NULL
                ) t
            ) TO STDOUT
        " > "$backup_file"
    
    # Upload to S3
    aws s3 cp "$backup_file" \
        "s3://co-ownership-backups/ipfs/pin-lists/pin_list_${TIMESTAMP}.json" \
        --storage-class STANDARD \
        --server-side-encryption AES256 \
        --region us-east-1
    
    log "Pin list backed up to S3"
}

# Generate report
generate_report() {
    log "Generating pinning report..."
    
    local report_file="${LOG_DIR}/report_${TIMESTAMP}.txt"
    
    cat > "$report_file" <<EOF
IPFS Pinning Report
Generated: $(date)
==================

Summary:
--------
EOF
    
    # Get statistics from database
    PGPASSWORD="$DB_PASSWORD" psql \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d "$DB_NAME" \
        -c "
            SELECT 
                COUNT(*) as total_documents,
                COUNT(CASE WHEN ipfs_cid IS NOT NULL THEN 1 END) as documents_with_cid,
                COUNT(CASE WHEN pin_status = 'pinned' THEN 1 END) as pinned_documents,
                COUNT(CASE WHEN pin_status = 'failed' THEN 1 END) as failed_pins,
                COUNT(CASE WHEN array_length(pinned_services, 1) >= 3 THEN 1 END) as fully_redundant
            FROM asset_documents
        " >> "$report_file"
    
    cat >> "$report_file" <<EOF

Pin Status by Service:
----------------------
EOF
    
    PGPASSWORD="$DB_PASSWORD" psql \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d "$DB_NAME" \
        -c "
            SELECT 
                unnest(pinned_services) as service,
                COUNT(*) as pin_count
            FROM asset_documents
            WHERE pinned_services IS NOT NULL
            GROUP BY service
            ORDER BY pin_count DESC
        " >> "$report_file"
    
    log "Report generated: $report_file"
    
    # Send report via email (if configured)
    if [ -n "${REPORT_EMAIL:-}" ]; then
        cat "$report_file" | mail -s "IPFS Pinning Report - $(date +%Y-%m-%d)" "$REPORT_EMAIL"
    fi
}

# Main execution
main() {
    log "=== IPFS Document Pinning Started ==="
    
    # Check prerequisites
    if ! command -v jq &> /dev/null; then
        error "jq not found. Please install jq."
        exit 1
    fi
    
    if ! command -v psql &> /dev/null; then
        error "psql not found. Please install PostgreSQL client."
        exit 1
    fi
    
    # Get unpinned documents
    local documents=$(get_unpinned_documents)
    
    if [ -z "$documents" ]; then
        log "No unpinned documents found"
    else
        local total=0
        local success=0
        local failed=0
        
        while IFS='|' read -r doc_id cid doc_type file_name created_at; do
            ((total++))
            
            if pin_document "$doc_id" "$cid" "$doc_type" "$file_name"; then
                ((success++))
            else
                ((failed++))
            fi
            
            # Rate limiting
            sleep 1
        done <<< "$documents"
        
        log "Pinning complete: $success/$total successful, $failed failed"
        send_metric "total_documents_processed" "$total"
        send_metric "successful_pins" "$success"
        send_metric "failed_pins" "$failed"
    fi
    
    # Verify existing pins
    verify_pins
    
    # Backup pin list
    backup_pin_list
    
    # Generate report
    generate_report
    
    log "=== IPFS Document Pinning Completed ==="
}

# Run main function
main "$@"
