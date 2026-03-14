#!/bin/bash

# IPFS Pin Verification Script
# Verifies that all documents are properly pinned across multiple services

set -euo pipefail

# Configuration
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LOG_DIR="${LOG_DIR:-/var/log/ipfs-pinning}"
TIMESTAMP=$(date +%Y%m%d_%H%M%S)
LOG_FILE="${LOG_DIR}/verify_${TIMESTAMP}.log"

# Load environment variables
if [ -f "${SCRIPT_DIR}/../../.env" ]; then
    source "${SCRIPT_DIR}/../../.env"
fi

# Pinning service credentials
PINATA_API_KEY="${PINATA_API_KEY}"
PINATA_API_SECRET="${PINATA_API_SECRET}"
FILEBASE_API_KEY="${FILEBASE_API_KEY}"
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

# Check pin status on Pinata
check_pinata() {
    local cid=$1
    
    local response=$(curl -s \
        "https://api.pinata.cloud/data/pinList?hashContains=${cid}&status=pinned" \
        -H "pinata_api_key: ${PINATA_API_KEY}" \
        -H "pinata_secret_api_key: ${PINATA_API_SECRET}")
    
    local count=$(echo "$response" | jq -r '.count // 0')
    
    if [ "$count" -gt 0 ]; then
        echo "pinned"
    else
        echo "not_pinned"
    fi
}

# Check pin status on Filebase
check_filebase() {
    local cid=$1
    
    local response=$(curl -s \
        "https://api.filebase.io/v1/ipfs/pins/${cid}" \
        -H "Authorization: Bearer ${FILEBASE_API_KEY}")
    
    local status=$(echo "$response" | jq -r '.status // "not_found"')
    
    if [ "$status" = "pinned" ]; then
        echo "pinned"
    else
        echo "not_pinned"
    fi
}

# Check pin status on Web3.Storage
check_web3storage() {
    local cid=$1
    
    local response=$(curl -s \
        "https://api.web3.storage/pins/${cid}" \
        -H "Authorization: Bearer ${WEB3_STORAGE_TOKEN}")
    
    local status=$(echo "$response" | jq -r '.status // "not_found"')
    
    if [ "$status" = "pinned" ]; then
        echo "pinned"
    else
        echo "not_pinned"
    fi
}

# Check content availability via gateway
check_gateway() {
    local cid=$1
    local gateway=${2:-https://gateway.pinata.cloud}
    
    local http_code=$(curl -s -o /dev/null -w "%{http_code}" \
        --max-time 10 \
        "${gateway}/ipfs/${cid}")
    
    if [ "$http_code" = "200" ]; then
        echo "available"
    else
        echo "unavailable"
    fi
}

# Verify single document
verify_document() {
    local doc_id=$1
    local cid=$2
    local expected_services=$3
    
    log "Verifying document: $doc_id (CID: $cid)"
    
    local pinata_status="unknown"
    local filebase_status="unknown"
    local web3_status="unknown"
    local gateway_status="unknown"
    
    # Check each service
    if echo "$expected_services" | grep -q "pinata"; then
        pinata_status=$(check_pinata "$cid")
        log "  Pinata: $pinata_status"
    fi
    
    if echo "$expected_services" | grep -q "filebase"; then
        filebase_status=$(check_filebase "$cid")
        log "  Filebase: $filebase_status"
    fi
    
    if echo "$expected_services" | grep -q "web3storage"; then
        web3_status=$(check_web3storage "$cid")
        log "  Web3.Storage: $web3_status"
    fi
    
    # Check gateway availability
    gateway_status=$(check_gateway "$cid")
    log "  Gateway: $gateway_status"
    
    # Count successful pins
    local pin_count=0
    [ "$pinata_status" = "pinned" ] && ((pin_count++))
    [ "$filebase_status" = "pinned" ] && ((pin_count++))
    [ "$web3_status" = "pinned" ] && ((pin_count++))
    
    # Determine overall status
    local overall_status="healthy"
    if [ $pin_count -lt 2 ]; then
        overall_status="degraded"
        error "  ⚠ Low redundancy: only $pin_count services have this content pinned"
    elif [ $pin_count -lt 3 ]; then
        overall_status="warning"
        log "  ⚠ Partial redundancy: $pin_count/3 services"
    else
        log "  ✓ Full redundancy: $pin_count/3 services"
    fi
    
    if [ "$gateway_status" != "available" ]; then
        overall_status="degraded"
        error "  ✗ Content not accessible via gateway"
    fi
    
    # Update database
    PGPASSWORD="$DB_PASSWORD" psql \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d "$DB_NAME" \
        -c "
            UPDATE asset_documents
            SET 
                last_pin_check = NOW(),
                pin_verification_status = '${overall_status}',
                pin_count = ${pin_count},
                gateway_accessible = $([ "$gateway_status" = "available" ] && echo "true" || echo "false")
            WHERE id = '${doc_id}'
        " > /dev/null
    
    echo "$overall_status"
}

# Get all documents to verify
get_documents_to_verify() {
    log "Fetching documents for verification..."
    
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
                array_to_string(pinned_services, ',') as services
            FROM asset_documents
            WHERE ipfs_cid IS NOT NULL
              AND (
                  last_pin_check IS NULL 
                  OR last_pin_check < NOW() - INTERVAL '24 hours'
              )
            ORDER BY last_pin_check ASC NULLS FIRST
            LIMIT 100
        "
}

# Generate verification report
generate_report() {
    log "Generating verification report..."
    
    local report_file="${LOG_DIR}/verification_report_${TIMESTAMP}.json"
    
    # Get statistics
    local stats=$(PGPASSWORD="$DB_PASSWORD" psql \
        -h "$DB_HOST" \
        -p "$DB_PORT" \
        -U "$DB_USER" \
        -d "$DB_NAME" \
        -tA \
        -c "
            SELECT json_build_object(
                'total_documents', COUNT(*),
                'healthy', COUNT(CASE WHEN pin_verification_status = 'healthy' THEN 1 END),
                'warning', COUNT(CASE WHEN pin_verification_status = 'warning' THEN 1 END),
                'degraded', COUNT(CASE WHEN pin_verification_status = 'degraded' THEN 1 END),
                'unknown', COUNT(CASE WHEN pin_verification_status IS NULL THEN 1 END),
                'gateway_accessible', COUNT(CASE WHEN gateway_accessible = true THEN 1 END),
                'gateway_inaccessible', COUNT(CASE WHEN gateway_accessible = false THEN 1 END),
                'avg_pin_count', AVG(pin_count),
                'last_check', MAX(last_pin_check)
            )
            FROM asset_documents
            WHERE ipfs_cid IS NOT NULL
        ")
    
    echo "$stats" | jq '.' > "$report_file"
    
    log "Report saved to: $report_file"
    
    # Display summary
    echo ""
    echo "Verification Summary:"
    echo "===================="
    echo "$stats" | jq -r '
        "Total Documents: \(.total_documents)",
        "Healthy: \(.healthy)",
        "Warning: \(.warning)",
        "Degraded: \(.degraded)",
        "Unknown: \(.unknown)",
        "Gateway Accessible: \(.gateway_accessible)",
        "Gateway Inaccessible: \(.gateway_inaccessible)",
        "Average Pin Count: \(.avg_pin_count)"
    '
    echo ""
    
    # Send metrics to CloudWatch
    echo "$stats" | jq -r '
        .healthy,
        .warning,
        .degraded,
        .gateway_accessible,
        .gateway_inaccessible,
        .avg_pin_count
    ' | {
        read healthy
        read warning
        read degraded
        read accessible
        read inaccessible
        read avg_pins
        
        aws cloudwatch put-metric-data \
            --namespace "CoOwnership/IPFS" \
            --metric-name "healthy_pins" \
            --value "$healthy" \
            --dimensions Service=IPFS,Environment=Production \
            --region us-east-1 || true
        
        aws cloudwatch put-metric-data \
            --namespace "CoOwnership/IPFS" \
            --metric-name "degraded_pins" \
            --value "$degraded" \
            --dimensions Service=IPFS,Environment=Production \
            --region us-east-1 || true
        
        aws cloudwatch put-metric-data \
            --namespace "CoOwnership/IPFS" \
            --metric-name "gateway_accessible" \
            --value "$accessible" \
            --dimensions Service=IPFS,Environment=Production \
            --region us-east-1 || true
    }
    
    # Check for critical issues
    local degraded_count=$(echo "$stats" | jq -r '.degraded')
    if [ "$degraded_count" -gt 0 ]; then
        error "Found $degraded_count documents with degraded pin status"
        
        # Send alert
        if [ -n "${ALERT_WEBHOOK:-}" ]; then
            curl -X POST "$ALERT_WEBHOOK" \
                -H "Content-Type: application/json" \
                -d "{
                    \"text\": \"⚠️ IPFS Pin Verification Alert: $degraded_count documents have degraded pin status\",
                    \"severity\": \"warning\"
                }" || true
        fi
    fi
}

# Main execution
main() {
    log "=== IPFS Pin Verification Started ==="
    
    # Check prerequisites
    if ! command -v jq &> /dev/null; then
        error "jq not found. Please install jq."
        exit 1
    fi
    
    # Get documents to verify
    local documents=$(get_documents_to_verify)
    
    if [ -z "$documents" ]; then
        log "No documents need verification"
    else
        local total=0
        local healthy=0
        local warning=0
        local degraded=0
        
        while IFS='|' read -r doc_id cid services; do
            ((total++))
            
            local status=$(verify_document "$doc_id" "$cid" "$services")
            
            case "$status" in
                healthy)
                    ((healthy++))
                    ;;
                warning)
                    ((warning++))
                    ;;
                degraded)
                    ((degraded++))
                    ;;
            esac
            
            # Rate limiting
            sleep 2
        done <<< "$documents"
        
        log "Verification complete: $total documents checked"
        log "  Healthy: $healthy"
        log "  Warning: $warning"
        log "  Degraded: $degraded"
    fi
    
    # Generate report
    generate_report
    
    log "=== IPFS Pin Verification Completed ==="
}

# Run main function
main "$@"
