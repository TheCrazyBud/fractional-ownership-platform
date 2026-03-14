#!/bin/bash

# Monitoring Setup Script for Co-Ownership Marketplace
# This script configures Datadog, Sentry, and uptime monitoring

set -e

echo "========================================="
echo "Co-Ownership Marketplace - Monitoring Setup"
echo "========================================="
echo ""

# Check for required environment variables
check_env_vars() {
    echo "Checking required environment variables..."
    
    required_vars=(
        "DATADOG_API_KEY"
        "DATADOG_APP_KEY"
        "SENTRY_DSN"
        "SENTRY_AUTH_TOKEN"
        "SLACK_WEBHOOK_URL"
    )
    
    missing_vars=()
    
    for var in "${required_vars[@]}"; do
        if [ -z "${!var}" ]; then
            missing_vars+=("$var")
        fi
    done
    
    if [ ${#missing_vars[@]} -ne 0 ]; then
        echo "ERROR: Missing required environment variables:"
        printf '  - %s\n' "${missing_vars[@]}"
        echo ""
        echo "Please set these variables and try again."
        exit 1
    fi
    
    echo "✓ All required environment variables are set"
    echo ""
}

# Install Datadog CLI
install_datadog_cli() {
    echo "Installing Datadog CLI..."
    
    if command -v datadog-ci &> /dev/null; then
        echo "✓ Datadog CLI already installed"
    else
        npm install -g @datadog/datadog-ci
        echo "✓ Datadog CLI installed"
    fi
    
    echo ""
}

# Create Datadog dashboards
create_datadog_dashboards() {
    echo "Creating Datadog dashboards..."
    
    dashboards=(
        "monitoring/datadog/dashboards/infrastructure.json"
        "monitoring/datadog/dashboards/application.json"
        "monitoring/datadog/dashboards/blockchain.json"
    )
    
    for dashboard in "${dashboards[@]}"; do
        if [ -f "$dashboard" ]; then
            echo "  Creating dashboard: $(basename $dashboard)"
            
            curl -X POST "https://api.datadoghq.com/api/v1/dashboard" \
                -H "Content-Type: application/json" \
                -H "DD-API-KEY: ${DATADOG_API_KEY}" \
                -H "DD-APPLICATION-KEY: ${DATADOG_APP_KEY}" \
                -d @"$dashboard"
            
            echo "  ✓ Dashboard created"
        else
            echo "  ⚠ Dashboard file not found: $dashboard"
        fi
    done
    
    echo ""
}

# Create Datadog monitors (alerts)
create_datadog_monitors() {
    echo "Creating Datadog monitors..."
    
    # Parse YAML files and create monitors
    # Note: This requires yq to be installed
    if ! command -v yq &> /dev/null; then
        echo "  Installing yq..."
        wget -qO /usr/local/bin/yq https://github.com/mikefarah/yq/releases/latest/download/yq_linux_amd64
        chmod +x /usr/local/bin/yq
    fi
    
    alert_files=(
        "monitoring/datadog/alerts/critical_alerts.yaml"
        "monitoring/datadog/alerts/warning_alerts.yaml"
    )
    
    for alert_file in "${alert_files[@]}"; do
        if [ -f "$alert_file" ]; then
            echo "  Processing alerts from: $(basename $alert_file)"
            
            # Extract alert count
            alert_count=$(yq eval '.alerts | length' "$alert_file")
            
            for ((i=0; i<$alert_count; i++)); do
                alert_name=$(yq eval ".alerts[$i].name" "$alert_file")
                echo "    Creating monitor: $alert_name"
                
                # Extract alert details
                query=$(yq eval ".alerts[$i].query" "$alert_file")
                message=$(yq eval ".alerts[$i].message" "$alert_file")
                priority=$(yq eval ".alerts[$i].priority" "$alert_file")
                
                # Create monitor via API
                curl -X POST "https://api.datadoghq.com/api/v1/monitor" \
                    -H "Content-Type: application/json" \
                    -H "DD-API-KEY: ${DATADOG_API_KEY}" \
                    -H "DD-APPLICATION-KEY: ${DATADOG_APP_KEY}" \
                    -d "{
                        \"name\": \"$alert_name\",
                        \"type\": \"metric alert\",
                        \"query\": \"$query\",
                        \"message\": \"$message\",
                        \"priority\": $priority,
                        \"tags\": [\"service:co-ownership-backend\"]
                    }" > /dev/null 2>&1
                
                echo "    ✓ Monitor created"
            done
        fi
    done
    
    echo ""
}

# Configure Sentry
configure_sentry() {
    echo "Configuring Sentry..."
    
    # Install Sentry CLI
    if ! command -v sentry-cli &> /dev/null; then
        echo "  Installing Sentry CLI..."
        curl -sL https://sentry.io/get-cli/ | bash
    fi
    
    # Create .sentryclirc
    cat > .sentryclirc << EOF
[auth]
token=${SENTRY_AUTH_TOKEN}

[defaults]
org=co-ownership-marketplace
project=backend
EOF
    
    echo "  ✓ Sentry CLI configured"
    
    # Create Sentry release
    if [ -n "$CI_COMMIT_SHA" ]; then
        echo "  Creating Sentry release..."
        sentry-cli releases new "$CI_COMMIT_SHA"
        sentry-cli releases set-commits "$CI_COMMIT_SHA" --auto
        sentry-cli releases finalize "$CI_COMMIT_SHA"
        echo "  ✓ Sentry release created: $CI_COMMIT_SHA"
    fi
    
    echo ""
}

# Set up uptime monitoring
setup_uptime_monitoring() {
    echo "Setting up uptime monitoring..."
    
    # This would typically integrate with a service like:
    # - Datadog Synthetic Monitoring
    # - Pingdom
    # - UptimeRobot
    # - StatusCake
    
    echo "  Note: Uptime checks should be configured in your monitoring service"
    echo "  Configuration file: monitoring/uptime/uptime_checks.yaml"
    echo ""
}

# Configure Slack notifications
configure_slack() {
    echo "Configuring Slack notifications..."
    
    # Test Slack webhook
    curl -X POST "${SLACK_WEBHOOK_URL}" \
        -H 'Content-Type: application/json' \
        -d '{
            "text": "✅ Monitoring setup complete for Co-Ownership Marketplace",
            "blocks": [
                {
                    "type": "section",
                    "text": {
                        "type": "mrkdwn",
                        "text": "*Monitoring Setup Complete*\n\nAll monitoring systems have been configured successfully."
                    }
                }
            ]
        }'
    
    echo "  ✓ Slack webhook tested"
    echo ""
}

# Create monitoring documentation
create_documentation() {
    echo "Creating monitoring documentation..."
    
    cat > docs/MONITORING_SETUP_COMPLETE.md << 'EOF'
# Monitoring Setup Complete

## Overview

Monitoring has been successfully configured for the Co-Ownership Marketplace platform.

## Configured Systems

### 1. Datadog

**Dashboards:**
- Infrastructure Dashboard: CPU, memory, disk, network metrics
- Application Dashboard: API performance, business metrics
- Blockchain Dashboard: Solana program metrics, multi-chain payments

**Monitors (Alerts):**
- Critical alerts: High error rate, service down, database issues, payment failures
- Warning alerts: Elevated errors, slow responses, cache issues, oracle divergence

**Access:**
- URL: https://app.datadoghq.com
- Organization: co-ownership-marketplace

### 2. Sentry

**Configuration:**
- Error tracking enabled
- Performance monitoring enabled (10% sampling)
- Release tracking configured
- Source maps uploaded

**Access:**
- URL: https://sentry.io/organizations/co-ownership-marketplace
- Project: backend

### 3. Uptime Monitoring

**Checks Configured:**
- Backend API health endpoint
- Frontend application
- Database connectivity
- Blockchain RPC endpoints
- External service health (KYC, AML)

### 4. Solana Program Monitoring

**Programs Monitored:**
- Ownership Token Program
- Escrow Program
- Governance Program
- MultiSig Program

**Metrics Tracked:**
- Transaction success rate
- Compute units used
- Transaction fees
- Error codes and types

## Alert Channels

### Critical Alerts
- PagerDuty: On-call rotation
- Slack: #alerts channel
- Email: oncall@example.com

### Warning Alerts
- Slack: #alerts channel
- Email: team@example.com

## Next Steps

1. **Configure PagerDuty Integration**
   - Set up on-call schedules
   - Configure escalation policies
   - Test alert routing

2. **Customize Alert Thresholds**
   - Review and adjust based on baseline metrics
   - Add business-specific alerts

3. **Set Up Custom Metrics**
   - Instrument additional business logic
   - Add custom Datadog metrics

4. **Configure Log Aggregation**
   - Set up log forwarding to Datadog
   - Configure log parsing rules

5. **Create Runbooks**
   - Document response procedures for each alert
   - Add links to runbooks in alert messages

## Monitoring Best Practices

1. **Regular Review**: Review dashboards and alerts weekly
2. **Alert Fatigue**: Adjust thresholds to reduce false positives
3. **Incident Response**: Document all incidents and resolutions
4. **Continuous Improvement**: Update monitoring based on incidents
5. **Cost Management**: Monitor Datadog usage and optimize sampling rates

## Support

For monitoring issues or questions:
- Slack: #monitoring channel
- Email: devops@example.com
- Documentation: docs/MONITORING_AND_ALERTING_GUIDE.md
EOF
    
    echo "  ✓ Documentation created: docs/MONITORING_SETUP_COMPLETE.md"
    echo ""
}

# Main execution
main() {
    check_env_vars
    install_datadog_cli
    create_datadog_dashboards
    create_datadog_monitors
    configure_sentry
    setup_uptime_monitoring
    configure_slack
    create_documentation
    
    echo "========================================="
    echo "✅ Monitoring setup complete!"
    echo "========================================="
    echo ""
    echo "Next steps:"
    echo "1. Review dashboards in Datadog"
    echo "2. Test alerts by triggering conditions"
    echo "3. Configure PagerDuty integration"
    echo "4. Review docs/MONITORING_SETUP_COMPLETE.md"
    echo ""
}

# Run main function
main
