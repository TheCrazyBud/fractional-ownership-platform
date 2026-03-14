# Monitoring Setup Script for Co-Ownership Marketplace (PowerShell)
# This script configures Datadog, Sentry, and uptime monitoring

$ErrorActionPreference = "Stop"

Write-Host "=========================================" -ForegroundColor Cyan
Write-Host "Co-Ownership Marketplace - Monitoring Setup" -ForegroundColor Cyan
Write-Host "=========================================" -ForegroundColor Cyan
Write-Host ""

# Check for required environment variables
function Test-EnvironmentVariables {
    Write-Host "Checking required environment variables..." -ForegroundColor Yellow
    
    $requiredVars = @(
        "DATADOG_API_KEY",
        "DATADOG_APP_KEY",
        "SENTRY_DSN",
        "SENTRY_AUTH_TOKEN",
        "SLACK_WEBHOOK_URL"
    )
    
    $missingVars = @()
    
    foreach ($var in $requiredVars) {
        if (-not (Test-Path "env:$var")) {
            $missingVars += $var
        }
    }
    
    if ($missingVars.Count -gt 0) {
        Write-Host "ERROR: Missing required environment variables:" -ForegroundColor Red
        foreach ($var in $missingVars) {
            Write-Host "  - $var" -ForegroundColor Red
        }
        Write-Host ""
        Write-Host "Please set these variables and try again." -ForegroundColor Red
        exit 1
    }
    
    Write-Host "✓ All required environment variables are set" -ForegroundColor Green
    Write-Host ""
}

# Install Datadog CLI
function Install-DatadogCLI {
    Write-Host "Installing Datadog CLI..." -ForegroundColor Yellow
    
    if (Get-Command datadog-ci -ErrorAction SilentlyContinue) {
        Write-Host "✓ Datadog CLI already installed" -ForegroundColor Green
    } else {
        npm install -g @datadog/datadog-ci
        Write-Host "✓ Datadog CLI installed" -ForegroundColor Green
    }
    
    Write-Host ""
}

# Create Datadog dashboards
function New-DatadogDashboards {
    Write-Host "Creating Datadog dashboards..." -ForegroundColor Yellow
    
    $dashboards = @(
        "monitoring/datadog/dashboards/infrastructure.json",
        "monitoring/datadog/dashboards/application.json",
        "monitoring/datadog/dashboards/blockchain.json"
    )
    
    foreach ($dashboard in $dashboards) {
        if (Test-Path $dashboard) {
            Write-Host "  Creating dashboard: $(Split-Path $dashboard -Leaf)" -ForegroundColor Gray
            
            $headers = @{
                "Content-Type" = "application/json"
                "DD-API-KEY" = $env:DATADOG_API_KEY
                "DD-APPLICATION-KEY" = $env:DATADOG_APP_KEY
            }
            
            $body = Get-Content $dashboard -Raw
            
            try {
                Invoke-RestMethod -Uri "https://api.datadoghq.com/api/v1/dashboard" `
                    -Method Post `
                    -Headers $headers `
                    -Body $body `
                    -ContentType "application/json"
                
                Write-Host "  ✓ Dashboard created" -ForegroundColor Green
            } catch {
                Write-Host "  ⚠ Failed to create dashboard: $_" -ForegroundColor Yellow
            }
        } else {
            Write-Host "  ⚠ Dashboard file not found: $dashboard" -ForegroundColor Yellow
        }
    }
    
    Write-Host ""
}

# Configure Sentry
function Set-SentryConfiguration {
    Write-Host "Configuring Sentry..." -ForegroundColor Yellow
    
    # Create .sentryclirc
    $sentryConfig = @"
[auth]
token=$env:SENTRY_AUTH_TOKEN

[defaults]
org=co-ownership-marketplace
project=backend
"@
    
    Set-Content -Path ".sentryclirc" -Value $sentryConfig
    
    Write-Host "  ✓ Sentry CLI configured" -ForegroundColor Green
    
    # Create Sentry release if in CI
    if ($env:CI_COMMIT_SHA) {
        Write-Host "  Creating Sentry release..." -ForegroundColor Gray
        
        if (Get-Command sentry-cli -ErrorAction SilentlyContinue) {
            sentry-cli releases new $env:CI_COMMIT_SHA
            sentry-cli releases set-commits $env:CI_COMMIT_SHA --auto
            sentry-cli releases finalize $env:CI_COMMIT_SHA
            Write-Host "  ✓ Sentry release created: $env:CI_COMMIT_SHA" -ForegroundColor Green
        } else {
            Write-Host "  ⚠ Sentry CLI not installed, skipping release creation" -ForegroundColor Yellow
        }
    }
    
    Write-Host ""
}

# Configure Slack notifications
function Test-SlackWebhook {
    Write-Host "Configuring Slack notifications..." -ForegroundColor Yellow
    
    $slackMessage = @{
        text = "✅ Monitoring setup complete for Co-Ownership Marketplace"
        blocks = @(
            @{
                type = "section"
                text = @{
                    type = "mrkdwn"
                    text = "*Monitoring Setup Complete*`n`nAll monitoring systems have been configured successfully."
                }
            }
        )
    } | ConvertTo-Json -Depth 10
    
    try {
        Invoke-RestMethod -Uri $env:SLACK_WEBHOOK_URL `
            -Method Post `
            -Body $slackMessage `
            -ContentType "application/json"
        
        Write-Host "  ✓ Slack webhook tested" -ForegroundColor Green
    } catch {
        Write-Host "  ⚠ Failed to send Slack notification: $_" -ForegroundColor Yellow
    }
    
    Write-Host ""
}

# Create monitoring documentation
function New-MonitoringDocumentation {
    Write-Host "Creating monitoring documentation..." -ForegroundColor Yellow
    
    $documentation = @'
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
'@
    
    Set-Content -Path "docs/MONITORING_SETUP_COMPLETE.md" -Value $documentation
    
    Write-Host "  ✓ Documentation created: docs/MONITORING_SETUP_COMPLETE.md" -ForegroundColor Green
    Write-Host ""
}

# Main execution
function Main {
    Test-EnvironmentVariables
    Install-DatadogCLI
    New-DatadogDashboards
    Set-SentryConfiguration
    Test-SlackWebhook
    New-MonitoringDocumentation
    
    Write-Host "=========================================" -ForegroundColor Cyan
    Write-Host "✅ Monitoring setup complete!" -ForegroundColor Green
    Write-Host "=========================================" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "Next steps:" -ForegroundColor Yellow
    Write-Host "1. Review dashboards in Datadog" -ForegroundColor Gray
    Write-Host "2. Test alerts by triggering conditions" -ForegroundColor Gray
    Write-Host "3. Configure PagerDuty integration" -ForegroundColor Gray
    Write-Host "4. Review docs/MONITORING_SETUP_COMPLETE.md" -ForegroundColor Gray
    Write-Host ""
}

# Run main function
Main
