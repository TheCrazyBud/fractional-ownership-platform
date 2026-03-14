# Monitoring Configuration

This directory contains all monitoring and alerting configurations for the Co-Ownership Marketplace platform.

## Directory Structure

```
monitoring/
├── datadog/
│   ├── dashboards/          # Datadog dashboard definitions
│   │   ├── infrastructure.json
│   │   ├── application.json
│   │   └── blockchain.json
│   └── alerts/              # Datadog alert/monitor definitions
│       ├── critical_alerts.yaml
│       └── warning_alerts.yaml
├── sentry/
│   └── sentry.yaml          # Sentry error tracking configuration
├── uptime/
│   └── uptime_checks.yaml   # Uptime monitoring configuration
├── solana/
│   └── program_monitoring.yaml  # Solana program monitoring
└── README.md                # This file
```

## Quick Start

### Prerequisites

1. **Datadog Account**
   - Sign up at https://www.datadoghq.com
   - Get API key and Application key
   - Set environment variables:
     ```bash
     export DATADOG_API_KEY="your_api_key"
     export DATADOG_APP_KEY="your_app_key"
     ```

2. **Sentry Account**
   - Sign up at https://sentry.io
   - Create organization and project
   - Get DSN and auth token
   - Set environment variables:
     ```bash
     export SENTRY_DSN="your_dsn"
     export SENTRY_AUTH_TOKEN="your_auth_token"
     ```

3. **Slack Workspace**
   - Create incoming webhook
   - Set environment variable:
     ```bash
     export SLACK_WEBHOOK_URL="your_webhook_url"
     ```

### Setup

Run the monitoring setup script:

```bash
# Linux/Mac
./scripts/setup_monitoring.sh

# Windows
.\scripts\setup_monitoring.ps1
```

This script will:
1. Validate environment variables
2. Install required CLI tools
3. Create Datadog dashboards
4. Configure Datadog monitors (alerts)
5. Set up Sentry error tracking
6. Test Slack notifications
7. Generate documentation

## Datadog Configuration

### Dashboards

#### 1. Infrastructure Dashboard
Monitors system-level metrics:
- CPU usage by host
- Memory usage by host
- Disk usage
- Network I/O
- Container health

**Access:** Datadog UI → Dashboards → "Co-Ownership Platform - Infrastructure"

#### 2. Application Dashboard
Monitors application-level metrics:
- HTTP requests by endpoint
- API response times (p95)
- Error rates (4xx, 5xx)
- Business metrics (payments, assets, users)
- Database query performance
- Cache hit rates

**Access:** Datadog UI → Dashboards → "Co-Ownership Platform - Application Metrics"

#### 3. Blockchain Dashboard
Monitors blockchain interactions:
- Solana transaction success/failure rates
- Compute units used
- Multi-chain payment metrics
- Token operations
- Governance activity
- Oracle price divergence

**Access:** Datadog UI → Dashboards → "Co-Ownership Platform - Blockchain Monitoring"

### Alerts

#### Critical Alerts (PagerDuty + Slack)
- **High Error Rate**: >50 5xx errors in 5 minutes
- **Service Down**: Backend service unreachable
- **Database Connection Pool Exhausted**: >90% utilization
- **Payment Processing Failure Spike**: >10 failures in 15 minutes
- **Solana Transaction Failures**: >20 failures in 10 minutes
- **Memory Usage Critical**: >90% memory usage
- **Disk Space Critical**: >85% disk usage

#### Warning Alerts (Slack only)
- **Elevated Error Rate**: >20 5xx errors in 10 minutes
- **Slow API Response Time**: >1000ms average
- **Low Cache Hit Rate**: <70% hit rate
- **Oracle Price Divergence**: >5% divergence
- **High Database Query Time**: >500ms average
- **KYC Verification Failures**: >10 failures per hour
- **Unusual User Registration Spike**: Anomaly detection
- **Solana RPC Rate Limiting**: >5 rate limited requests

### Custom Metrics

To send custom metrics from your application:

```rust
use ddtrace::Tracer;

// Increment counter
tracer.increment("payment.processed", 1, &["chain:solana"]);

// Record gauge
tracer.gauge("database.connections.active", 42.0, &["pool:main"]);

// Record histogram
tracer.histogram("http.response_time", 123.45, &["endpoint:/api/assets"]);

// Record distribution
tracer.distribution("payment.amount", 1000.0, &["currency:usd"]);
```

## Sentry Configuration

### Error Tracking

Sentry is configured to capture:
- All unhandled errors (100% sampling)
- Performance transactions (10% sampling)
- Critical operations (100% sampling):
  - Payment processing
  - Token transfers
  - Governance voting

### Integration

Add Sentry to your Rust application:

```rust
use sentry;

fn main() {
    let _guard = sentry::init((
        env::var("SENTRY_DSN").unwrap(),
        sentry::ClientOptions {
            release: sentry::release_name!(),
            environment: Some(env::var("ENVIRONMENT").unwrap().into()),
            traces_sample_rate: 0.1,
            ..Default::default()
        },
    ));

    // Your application code
}
```

### Error Context

Enrich errors with context:

```rust
sentry::configure_scope(|scope| {
    scope.set_user(Some(sentry::User {
        id: Some(user_id.to_string()),
        email: Some(user_email.clone()),
        ..Default::default()
    }));
    
    scope.set_tag("asset_id", asset_id);
    scope.set_tag("payment_chain", "solana");
    
    scope.set_extra("transaction_hash", tx_hash.into());
});
```

## Uptime Monitoring

### HTTP Endpoint Checks

Configured checks:
- **Backend API Health**: Every 60s from 4 regions
- **Frontend Application**: Every 60s from 2 regions
- **Asset Listing API**: Every 120s
- **Payment Service Health**: Every 60s

### SSL Certificate Monitoring

Monitors SSL certificates for:
- api.co-ownership.example.com
- app.co-ownership.example.com

Alerts 30 days before expiration.

### Database Connectivity

Monitors:
- PostgreSQL primary database
- Redis cache

### Blockchain RPC Endpoints

Monitors health of:
- Solana RPC (mainnet)
- Ethereum RPC
- Bitcoin RPC

### External Services

Monitors:
- Sumsub KYC API
- Chainalysis AML API

## Solana Program Monitoring

### Monitored Programs

1. **Ownership Token Program**
   - Token minting
   - Transfers with restrictions
   - Revenue distribution

2. **Escrow Program**
   - Sell order creation
   - Buy order fulfillment
   - Order cancellation

3. **Governance Program**
   - Proposal creation
   - Vote casting
   - Proposal execution

4. **MultiSig Program**
   - Transaction submission
   - Confirmations
   - Execution

### Metrics Tracked

- Transaction success rate
- Transaction failure count (by error code)
- Compute units used
- Transaction fees
- Instruction execution time
- Account data size

### Log Monitoring

Custom log patterns are parsed to extract:
- Token transfers (from, to, amount)
- Proposals created (id, type)
- Votes cast (proposal, voter, support)
- Revenue distributions (asset, amount)

### Alerts

- High transaction failure rate
- Compute units near limit (>1.2M)
- Program upgrades detected
- Unusual transaction volume
- Account rent depletion

## Alert Channels

### Slack

Channels:
- `#alerts` - Critical and warning alerts
- `#blockchain-alerts` - Blockchain-specific alerts
- `#compliance-alerts` - KYC/AML alerts
- `#deployments` - Deployment notifications

### PagerDuty

Services:
- `backend-api` - Backend service alerts
- `payment-service` - Payment processing alerts
- `blockchain-rpc` - Blockchain RPC alerts
- `database` - Database alerts
- `solana-programs` - Solana program alerts

### Email

Distribution lists:
- `oncall@example.com` - Critical alerts
- `backend-team@example.com` - Backend alerts
- `frontend-team@example.com` - Frontend alerts
- `devops@example.com` - Infrastructure alerts

## Runbooks

For each alert, create a runbook documenting:
1. **What it means**: Description of the alert condition
2. **Impact**: What users experience
3. **Investigation steps**: How to diagnose the issue
4. **Resolution steps**: How to fix the issue
5. **Prevention**: How to prevent recurrence

Store runbooks in `docs/runbooks/` directory.

## Testing Alerts

### Test Critical Alerts

```bash
# Trigger high error rate
for i in {1..60}; do
  curl https://api.co-ownership.example.com/api/trigger-error
done

# Trigger memory alert (requires access to server)
stress --vm 1 --vm-bytes 90% --timeout 300s
```

### Test Warning Alerts

```bash
# Trigger slow response time
curl https://api.co-ownership.example.com/api/slow-endpoint

# Trigger cache miss
redis-cli FLUSHALL
```

## Maintenance

### Weekly Tasks

1. Review dashboard metrics
2. Check alert noise (false positives)
3. Verify uptime check results
4. Review Sentry error trends

### Monthly Tasks

1. Review and adjust alert thresholds
2. Update runbooks based on incidents
3. Audit monitoring coverage
4. Review monitoring costs

### Quarterly Tasks

1. Conduct monitoring effectiveness review
2. Update monitoring strategy
3. Train team on new monitoring features
4. Review and update escalation policies

## Troubleshooting

### Datadog Agent Not Reporting

```bash
# Check agent status
datadog-agent status

# Check agent logs
tail -f /var/log/datadog/agent.log

# Restart agent
systemctl restart datadog-agent
```

### Sentry Not Capturing Errors

```bash
# Test Sentry DSN
sentry-cli send-event -m "Test message"

# Check Sentry configuration
cat .sentryclirc

# Verify environment variable
echo $SENTRY_DSN
```

### Missing Metrics

1. Check metric name spelling
2. Verify tags are correct
3. Check sampling rate
4. Review Datadog agent configuration

## Cost Optimization

### Datadog

- Use metric sampling for high-volume metrics
- Set appropriate retention periods
- Use log exclusion filters
- Monitor custom metric count

### Sentry

- Adjust traces sample rate (currently 10%)
- Use before-send hooks to filter events
- Set appropriate data retention
- Monitor event quota usage

## Support

For monitoring issues:
- Slack: `#monitoring` channel
- Email: devops@example.com
- Documentation: docs/MONITORING_AND_ALERTING_GUIDE.md

## References

- [Datadog Documentation](https://docs.datadoghq.com/)
- [Sentry Documentation](https://docs.sentry.io/)
- [Solana Monitoring Best Practices](https://docs.solana.com/cluster/metrics)
- [SRE Book - Monitoring Distributed Systems](https://sre.google/sre-book/monitoring-distributed-systems/)
