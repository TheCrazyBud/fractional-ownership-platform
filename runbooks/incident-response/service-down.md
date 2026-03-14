# Service Down Incident Response Runbook

## Overview

This runbook provides immediate response procedures when the Co-Ownership Marketplace platform experiences a complete service outage.

## Severity: P0 - Critical

**Response Time**: Immediate (< 5 minutes)

## Detection

Service down is detected when:
- Health check endpoint returns 5XX errors
- ALB reports 0 healthy targets
- CloudWatch alarm: "Service Unavailable"
- Customer reports: Unable to access platform
- Uptime monitoring: Service unreachable

## Immediate Response (First 5 Minutes)

### Step 1: Acknowledge and Assess

```bash
# Check ALB target health
aws elbv2 describe-target-health \
  --target-group-arn <TARGET_GROUP_ARN> \
  --region us-east-1

# Check ECS service status
aws ecs describe-services \
  --cluster co-ownership-marketplace-production-cluster \
  --services co-ownership-marketplace-production-backend \
  --region us-east-1

# Check running tasks
aws ecs list-tasks \
  --cluster co-ownership-marketplace-production-cluster \
  --service-name co-ownership-marketplace-production-backend \
  --desired-status RUNNING \
  --region us-east-1
```

### Step 2: Notify Team

```bash
# Post to Slack #incidents channel
curl -X POST https://hooks.slack.com/services/YOUR/WEBHOOK/URL \
  -H 'Content-Type: application/json' \
  -d '{
    "text": "🚨 P0 INCIDENT: Service Down",
    "attachments": [
      {
        "color": "danger",
        "fields": [
          {
            "title": "Status",
            "value": "Service Unavailable",
            "short": true
          },
          {
            "title": "Responder",
            "value": "@oncall",
            "short": true
          }
        ]
      }
    ]
  }'

# Page on-call engineer
# (PagerDuty will auto-page based on CloudWatch alarm)
```

### Step 3: Check Infrastructure

```bash
# Check RDS status
aws rds describe-db-instances \
  --db-instance-identifier co-ownership-marketplace-production-postgres \
  --query 'DBInstances[0].DBInstanceStatus' \
  --region us-east-1

# Check ElastiCache status
aws elasticache describe-replication-groups \
  --replication-group-id co-ownership-marketplace-production-redis \
  --query 'ReplicationGroups[0].Status' \
  --region us-east-1

# Check VPC and subnets
aws ec2 describe-subnets \
  --subnet-ids <SUBNET_IDS> \
  --region us-east-1
```

## Diagnosis (Minutes 5-15)

### Scenario A: No Running Tasks

**Symptoms**: ECS service has 0 running tasks

```bash
# Check stopped tasks
aws ecs list-tasks \
  --cluster co-ownership-marketplace-production-cluster \
  --service-name co-ownership-marketplace-production-backend \
  --desired-status STOPPED \
  --region us-east-1

# Get stop reason
aws ecs describe-tasks \
  --cluster co-ownership-marketplace-production-cluster \
  --tasks <TASK_ARN> \
  --region us-east-1 \
  --query 'tasks[0].stoppedReason'

# Check CloudWatch logs
aws logs tail /ecs/co-ownership-marketplace-production \
  --follow \
  --filter-pattern "ERROR" \
  --region us-east-1
```

**Resolution**:
```bash
# Force new deployment
aws ecs update-service \
  --cluster co-ownership-marketplace-production-cluster \
  --service co-ownership-marketplace-production-backend \
  --force-new-deployment \
  --region us-east-1

# If that fails, rollback to previous version
aws ecs update-service \
  --cluster co-ownership-marketplace-production-cluster \
  --service co-ownership-marketplace-production-backend \
  --task-definition co-ownership-marketplace-production-backend:<PREVIOUS_REVISION> \
  --force-new-deployment \
  --region us-east-1
```

### Scenario B: Tasks Running but Unhealthy

**Symptoms**: Tasks running but failing health checks

```bash
# Check task health
aws ecs describe-tasks \
  --cluster co-ownership-marketplace-production-cluster \
  --tasks $(aws ecs list-tasks \
    --cluster co-ownership-marketplace-production-cluster \
    --service-name co-ownership-marketplace-production-backend \
    --query 'taskArns[0]' \
    --output text) \
  --region us-east-1

# Test health endpoint directly
aws ecs execute-command \
  --cluster co-ownership-marketplace-production-cluster \
  --task <TASK_ID> \
  --container backend \
  --interactive \
  --command "curl -v http://localhost:8080/health"
```

**Resolution**:
```bash
# Check database connectivity
aws ecs execute-command \
  --cluster co-ownership-marketplace-production-cluster \
  --task <TASK_ID> \
  --container backend \
  --interactive \
  --command "psql $DATABASE_URL -c 'SELECT 1'"

# Check Redis connectivity
aws ecs execute-command \
  --cluster co-ownership-marketplace-production-cluster \
  --task <TASK_ID> \
  --container backend \
  --interactive \
  --command "redis-cli -u $REDIS_URL ping"

# If connectivity issues, check security groups
aws ec2 describe-security-groups \
  --group-ids <SECURITY_GROUP_IDS> \
  --region us-east-1
```

### Scenario C: Database Unavailable

**Symptoms**: Database connection errors in logs

```bash
# Check RDS status
aws rds describe-db-instances \
  --db-instance-identifier co-ownership-marketplace-production-postgres \
  --region us-east-1

# Check RDS events
aws rds describe-events \
  --source-identifier co-ownership-marketplace-production-postgres \
  --source-type db-instance \
  --duration 60 \
  --region us-east-1

# Check database connections
aws rds describe-db-instances \
  --db-instance-identifier co-ownership-marketplace-production-postgres \
  --query 'DBInstances[0].DBInstanceStatus' \
  --region us-east-1
```

**Resolution**:
```bash
# If database is down, check for failover
aws rds describe-db-instances \
  --db-instance-identifier co-ownership-marketplace-production-postgres \
  --query 'DBInstances[0].StatusInfos' \
  --region us-east-1

# Force failover to standby (Multi-AZ)
aws rds reboot-db-instance \
  --db-instance-identifier co-ownership-marketplace-production-postgres \
  --force-failover \
  --region us-east-1

# If database is corrupted, restore from snapshot
# See: runbooks/incident-response/database-failure.md
```

### Scenario D: ALB Issues

**Symptoms**: ALB not routing traffic

```bash
# Check ALB status
aws elbv2 describe-load-balancers \
  --load-balancer-arns <ALB_ARN> \
  --region us-east-1

# Check listeners
aws elbv2 describe-listeners \
  --load-balancer-arn <ALB_ARN> \
  --region us-east-1

# Check target group
aws elbv2 describe-target-groups \
  --target-group-arns <TARGET_GROUP_ARN> \
  --region us-east-1
```

**Resolution**:
```bash
# Verify target group health check settings
aws elbv2 modify-target-group \
  --target-group-arn <TARGET_GROUP_ARN> \
  --health-check-enabled \
  --health-check-path /health \
  --region us-east-1

# Check security group rules
aws ec2 describe-security-groups \
  --group-ids <ALB_SECURITY_GROUP_ID> \
  --region us-east-1
```

### Scenario E: AWS Service Outage

**Symptoms**: Multiple AWS services unavailable

```bash
# Check AWS Service Health Dashboard
# https://health.aws.amazon.com/health/status

# Check Personal Health Dashboard
aws health describe-events \
  --filter eventTypeCategories=issue \
  --region us-east-1

# Check affected services
aws health describe-affected-entities \
  --filter eventArns=<EVENT_ARN> \
  --region us-east-1
```

**Resolution**:
- Monitor AWS status page
- Prepare for failover to secondary region (if configured)
- Communicate with customers about AWS outage
- Document impact for post-mortem

## Recovery Actions

### Quick Fixes

1. **Restart Service**
```bash
aws ecs update-service \
  --cluster co-ownership-marketplace-production-cluster \
  --service co-ownership-marketplace-production-backend \
  --force-new-deployment \
  --region us-east-1
```

2. **Scale Up**
```bash
aws ecs update-service \
  --cluster co-ownership-marketplace-production-cluster \
  --service co-ownership-marketplace-production-backend \
  --desired-count 5 \
  --region us-east-1
```

3. **Rollback**
```bash
# See: runbooks/deployment/rollback-procedure.md
```

### Verification

```bash
# Check service is recovering
aws ecs describe-services \
  --cluster co-ownership-marketplace-production-cluster \
  --services co-ownership-marketplace-production-backend \
  --region us-east-1

# Monitor health checks
watch -n 10 'aws elbv2 describe-target-health \
  --target-group-arn <TARGET_GROUP_ARN> \
  --region us-east-1'

# Run smoke tests
curl -f https://api.example.com/health
curl -f https://api.example.com/api/v1/assets
```

## Communication

### Internal Communication

```bash
# Update Slack every 5 minutes
curl -X POST https://hooks.slack.com/services/YOUR/WEBHOOK/URL \
  -H 'Content-Type: application/json' \
  -d '{
    "text": "Update: Investigating service outage. ETA: 10 minutes"
  }'
```

### External Communication

**Status Page Update**:
```
Title: Service Unavailable
Status: Investigating
Message: We are currently experiencing technical difficulties. 
Our team is actively working to restore service. 
Updates will be provided every 15 minutes.
```

## Post-Incident

### Immediate Actions

- [ ] Verify service fully restored
- [ ] Monitor for 30 minutes
- [ ] Document timeline
- [ ] Notify stakeholders
- [ ] Update status page

### Follow-Up Actions

- [ ] Schedule post-mortem (within 24 hours)
- [ ] Analyze root cause
- [ ] Implement preventive measures
- [ ] Update runbooks
- [ ] Review monitoring and alerting

## Escalation

- **15 minutes**: No progress → Escalate to DevOps Lead
- **30 minutes**: Still down → Escalate to CTO
- **1 hour**: Still down → Consider external help (AWS Support)

## Contacts

- **On-Call Engineer**: PagerDuty
- **DevOps Lead**: devops@example.com / +1-XXX-XXX-XXXX
- **CTO**: cto@example.com / +1-XXX-XXX-XXXX
- **AWS Support**: 1-866-243-8852 (Enterprise Support)

## References

- [ECS Troubleshooting](https://docs.aws.amazon.com/AmazonECS/latest/developerguide/troubleshooting.html)
- [ALB Troubleshooting](https://docs.aws.amazon.com/elasticloadbalancing/latest/application/load-balancer-troubleshooting.html)
- [RDS Troubleshooting](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/CHAP_Troubleshooting.html)
