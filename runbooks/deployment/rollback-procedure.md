# Rollback Procedure Runbook

## Overview

This runbook provides step-by-step instructions for rolling back a failed deployment of the Co-Ownership Marketplace platform.

## When to Rollback

Initiate rollback if any of the following occur:

- **Critical Errors**: Error rate > 5% for more than 2 minutes
- **Service Unavailable**: Health checks failing for > 50% of tasks
- **Database Issues**: Connection failures or data corruption
- **Performance Degradation**: Response time > 5 seconds (p95)
- **Security Incident**: Vulnerability discovered in new version
- **Business Impact**: Customer-facing features broken

## Rollback Decision Matrix

| Severity | Error Rate | Response Time | Action |
|----------|-----------|---------------|--------|
| P0 - Critical | > 10% | > 10s | Immediate rollback |
| P1 - High | 5-10% | 5-10s | Rollback within 5 min |
| P2 - Medium | 1-5% | 2-5s | Investigate, rollback if not resolved in 15 min |
| P3 - Low | < 1% | < 2s | Monitor, consider rollback if worsening |

## Pre-Rollback Checklist

- [ ] Confirm rollback decision with on-call engineer
- [ ] Notify team in #incidents Slack channel
- [ ] Document current issue and symptoms
- [ ] Identify last known good version
- [ ] Verify blue environment still available

## Immediate Rollback (< 5 minutes)

### Step 1: Switch Traffic Back to Blue

```bash
# Get current listener configuration
aws elbv2 describe-listeners \
  --load-balancer-arn <ALB_ARN> \
  --region us-east-1

# Switch 100% traffic back to blue (old version)
aws elbv2 modify-listener \
  --listener-arn <LISTENER_ARN> \
  --default-actions Type=forward,TargetGroupArn=<BLUE_TARGET_GROUP_ARN> \
  --region us-east-1

# Verify traffic switch
aws elbv2 describe-listeners \
  --listener-arn <LISTENER_ARN> \
  --region us-east-1
```

**Expected Time**: 30 seconds

### Step 2: Verify Service Recovery

```bash
# Check health of blue targets
aws elbv2 describe-target-health \
  --target-group-arn <BLUE_TARGET_GROUP_ARN> \
  --region us-east-1

# Monitor error rates
aws cloudwatch get-metric-statistics \
  --namespace AWS/ApplicationELB \
  --metric-name HTTPCode_Target_5XX_Count \
  --dimensions Name=LoadBalancer,Value=<ALB_ARN_SUFFIX> \
  --start-time $(date -u -d '5 minutes ago' +%Y-%m-%dT%H:%M:%S) \
  --end-time $(date -u +%Y-%m-%dT%H:%M:%S) \
  --period 60 \
  --statistics Sum \
  --region us-east-1

# Check response times
aws cloudwatch get-metric-statistics \
  --namespace AWS/ApplicationELB \
  --metric-name TargetResponseTime \
  --dimensions Name=LoadBalancer,Value=<ALB_ARN_SUFFIX> \
  --start-time $(date -u -d '5 minutes ago' +%Y-%m-%dT%H:%M:%S) \
  --end-time $(date -u +%Y-%m-%dT%H:%M:%S) \
  --period 60 \
  --statistics Average \
  --region us-east-1
```

**Expected Time**: 2 minutes

### Step 3: Scale Down Green Environment

```bash
# Stop green tasks
aws ecs update-service \
  --cluster co-ownership-marketplace-production-cluster \
  --service co-ownership-marketplace-production-backend \
  --task-definition co-ownership-marketplace-production-backend:<OLD_REVISION> \
  --desired-count 3 \
  --force-new-deployment \
  --region us-east-1

# Monitor service update
aws ecs wait services-stable \
  --cluster co-ownership-marketplace-production-cluster \
  --services co-ownership-marketplace-production-backend \
  --region us-east-1
```

**Expected Time**: 2 minutes

## Database Rollback (if needed)

### Step 1: Assess Database State

```bash
# Connect to RDS instance
aws rds describe-db-instances \
  --db-instance-identifier co-ownership-marketplace-production-postgres \
  --region us-east-1

# Check for recent migrations
psql $DATABASE_URL -c "SELECT * FROM schema_migrations ORDER BY version DESC LIMIT 10;"
```

### Step 2: Rollback Migrations (if safe)

```bash
# Connect to ECS task
aws ecs execute-command \
  --cluster co-ownership-marketplace-production-cluster \
  --task <TASK_ID> \
  --container backend \
  --interactive \
  --command "/bin/bash"

# Inside container, rollback migrations
cd /app
./scripts/rollback-migration.sh <MIGRATION_VERSION>
```

**⚠️ WARNING**: Only rollback migrations if:
- No data has been written to new schema
- Rollback script has been tested
- Database backup is available

### Step 3: Restore from Backup (if necessary)

```bash
# List available snapshots
aws rds describe-db-snapshots \
  --db-instance-identifier co-ownership-marketplace-production-postgres \
  --region us-east-1 \
  --query 'DBSnapshots[*].[DBSnapshotIdentifier,SnapshotCreateTime]' \
  --output table

# Restore from snapshot (creates new instance)
aws rds restore-db-instance-from-db-snapshot \
  --db-instance-identifier co-ownership-marketplace-production-postgres-restored \
  --db-snapshot-identifier <SNAPSHOT_ID> \
  --db-instance-class db.t3.medium \
  --region us-east-1

# Wait for restore to complete
aws rds wait db-instance-available \
  --db-instance-identifier co-ownership-marketplace-production-postgres-restored \
  --region us-east-1

# Update application to use restored database
# (Update secrets in AWS Secrets Manager)
```

**Expected Time**: 15-30 minutes

## Post-Rollback Actions

### Step 1: Verify System Health

```bash
# Run smoke tests
curl -f https://api.example.com/health
curl -f https://api.example.com/api/v1/assets
curl -f https://api.example.com/api/v1/users/me

# Check all critical endpoints
./scripts/smoke-tests.sh production

# Monitor for 15 minutes
watch -n 60 'aws cloudwatch get-metric-statistics \
  --namespace AWS/ApplicationELB \
  --metric-name HTTPCode_Target_5XX_Count \
  --dimensions Name=LoadBalancer,Value=<ALB_ARN_SUFFIX> \
  --start-time $(date -u -d "5 minutes ago" +%Y-%m-%dT%H:%M:%S) \
  --end-time $(date -u +%Y-%m-%dT%H:%M:%S) \
  --period 60 \
  --statistics Sum \
  --region us-east-1'
```

### Step 2: Clean Up Failed Deployment

```bash
# Deregister failed task definition
aws ecs deregister-task-definition \
  --task-definition co-ownership-marketplace-production-backend:<FAILED_REVISION> \
  --region us-east-1

# Delete green target group
aws elbv2 delete-target-group \
  --target-group-arn <GREEN_TARGET_GROUP_ARN> \
  --region us-east-1

# Remove failed Docker images from ECR
aws ecr batch-delete-image \
  --repository-name co-ownership-marketplace \
  --image-ids imageTag=<FAILED_TAG> \
  --region us-east-1
```

### Step 3: Document Incident

Create incident report with:

- **Incident ID**: INC-YYYYMMDD-XXX
- **Start Time**: When issue was detected
- **End Time**: When rollback completed
- **Duration**: Total downtime
- **Root Cause**: What caused the failure
- **Impact**: Number of affected users, requests
- **Resolution**: Steps taken to resolve
- **Prevention**: How to prevent in future

```bash
# Generate incident report template
cat > incident-report-$(date +%Y%m%d-%H%M%S).md <<EOF
# Incident Report: INC-$(date +%Y%m%d)-XXX

## Summary
Brief description of the incident

## Timeline
- **Detection**: $(date -u +%Y-%m-%dT%H:%M:%SZ)
- **Rollback Started**: 
- **Rollback Completed**: 
- **Service Restored**: 

## Impact
- **Affected Users**: 
- **Failed Requests**: 
- **Downtime**: 

## Root Cause
Detailed explanation of what went wrong

## Resolution
Steps taken to resolve the issue

## Action Items
- [ ] Fix root cause
- [ ] Add monitoring for this scenario
- [ ] Update deployment checklist
- [ ] Conduct post-mortem

## Lessons Learned
What we learned and how to improve
EOF
```

### Step 4: Notify Stakeholders

```bash
# Send notification to Slack
curl -X POST https://hooks.slack.com/services/YOUR/WEBHOOK/URL \
  -H 'Content-Type: application/json' \
  -d '{
    "text": "🔄 Rollback completed successfully",
    "attachments": [
      {
        "color": "good",
        "fields": [
          {
            "title": "Environment",
            "value": "Production",
            "short": true
          },
          {
            "title": "Duration",
            "value": "5 minutes",
            "short": true
          },
          {
            "title": "Status",
            "value": "Service restored",
            "short": false
          }
        ]
      }
    ]
  }'

# Send email to stakeholders
aws sns publish \
  --topic-arn <SNS_TOPIC_ARN> \
  --subject "Production Rollback Completed" \
  --message "Rollback completed successfully. Service is now stable." \
  --region us-east-1
```

## Rollback Validation Checklist

- [ ] Traffic switched back to blue environment
- [ ] Error rate < 0.1%
- [ ] Response time < 500ms (p95)
- [ ] All health checks passing
- [ ] Database connections stable
- [ ] No customer complaints
- [ ] Monitoring dashboards green
- [ ] Incident documented
- [ ] Team notified

## Common Rollback Scenarios

### Scenario 1: Application Crashes on Startup

**Symptoms**:
- Tasks continuously restarting
- Health checks failing immediately
- No successful requests

**Rollback Steps**:
1. Switch traffic to blue (Step 1)
2. Stop green tasks
3. Investigate logs
4. Fix issue in staging

### Scenario 2: Database Migration Failure

**Symptoms**:
- Database connection errors
- Data integrity issues
- Migration stuck

**Rollback Steps**:
1. Switch traffic to blue
2. Rollback migration (if safe)
3. Or restore from backup
4. Verify data integrity

### Scenario 3: Performance Degradation

**Symptoms**:
- Slow response times
- High CPU/memory usage
- Timeouts

**Rollback Steps**:
1. Switch traffic to blue
2. Investigate resource usage
3. Optimize code
4. Re-test in staging

### Scenario 4: External Service Integration Failure

**Symptoms**:
- Third-party API errors
- Payment processing failures
- KYC/AML service unavailable

**Rollback Steps**:
1. Switch traffic to blue
2. Verify external service status
3. Check API credentials
4. Test integration in staging

## Emergency Contacts

- **On-Call Engineer**: PagerDuty
- **DevOps Lead**: +1-XXX-XXX-XXXX
- **CTO**: +1-XXX-XXX-XXXX
- **AWS Support**: 1-866-243-8852 (Enterprise Support)

## Post-Mortem Process

Schedule post-mortem meeting within 24 hours:

1. **Review Timeline**: What happened and when
2. **Identify Root Cause**: Why it happened
3. **Assess Impact**: Who was affected
4. **Action Items**: How to prevent recurrence
5. **Update Runbooks**: Document lessons learned

## Prevention Strategies

- **Better Testing**: Improve staging environment parity
- **Gradual Rollout**: Use canary deployments
- **Automated Rollback**: Implement automatic rollback on errors
- **Feature Flags**: Use feature flags for risky changes
- **Monitoring**: Add alerts for early detection

## References

- [AWS ECS Deployment Rollback](https://docs.aws.amazon.com/AmazonECS/latest/developerguide/deployment-type-ecs.html)
- [RDS Snapshot Restore](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/USER_RestoreFromSnapshot.html)
- [Incident Response Best Practices](https://response.pagerduty.com/)
