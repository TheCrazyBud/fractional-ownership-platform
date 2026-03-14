# Blue-Green Deployment Runbook

## Overview

This runbook describes the process for performing a blue-green deployment of the Co-Ownership Marketplace platform on AWS ECS Fargate.

## Prerequisites

- [ ] New Docker image built and pushed to ECR
- [ ] All tests passing in CI/CD pipeline
- [ ] Staging environment validated
- [ ] Database migrations tested (if applicable)
- [ ] Rollback plan prepared
- [ ] Team notified of deployment window

## Pre-Deployment Checklist

### 1. Verify Current State

```bash
# Check current ECS service status
aws ecs describe-services \
  --cluster co-ownership-marketplace-production-cluster \
  --services co-ownership-marketplace-production-backend \
  --region us-east-1

# Check current task definition
aws ecs describe-task-definition \
  --task-definition co-ownership-marketplace-production-backend \
  --region us-east-1

# Verify ALB health
aws elbv2 describe-target-health \
  --target-group-arn <TARGET_GROUP_ARN> \
  --region us-east-1
```

### 2. Backup Current Configuration

```bash
# Export current task definition
aws ecs describe-task-definition \
  --task-definition co-ownership-marketplace-production-backend \
  --region us-east-1 > task-definition-backup-$(date +%Y%m%d-%H%M%S).json

# Document current service configuration
aws ecs describe-services \
  --cluster co-ownership-marketplace-production-cluster \
  --services co-ownership-marketplace-production-backend \
  --region us-east-1 > service-backup-$(date +%Y%m%d-%H%M%S).json
```

### 3. Run Database Migrations (if needed)

```bash
# Connect to ECS task for migration
aws ecs execute-command \
  --cluster co-ownership-marketplace-production-cluster \
  --task <TASK_ID> \
  --container backend \
  --interactive \
  --command "/bin/bash"

# Inside container, run migrations
cd /app
./scripts/migrate.sh
```

## Deployment Process

### Phase 1: Create Green Environment

#### Step 1: Register New Task Definition

```bash
# Update task definition with new image
cat > new-task-definition.json <<EOF
{
  "family": "co-ownership-marketplace-production-backend",
  "networkMode": "awsvpc",
  "requiresCompatibilities": ["FARGATE"],
  "cpu": "1024",
  "memory": "2048",
  "executionRoleArn": "<EXECUTION_ROLE_ARN>",
  "taskRoleArn": "<TASK_ROLE_ARN>",
  "containerDefinitions": [
    {
      "name": "backend",
      "image": "<ECR_REPO>:<NEW_TAG>",
      "essential": true,
      "portMappings": [
        {
          "containerPort": 8080,
          "protocol": "tcp"
        }
      ],
      "environment": [
        {
          "name": "ENVIRONMENT",
          "value": "production"
        }
      ],
      "secrets": [
        {
          "name": "DATABASE_URL",
          "valueFrom": "<DATABASE_URL_SECRET_ARN>"
        },
        {
          "name": "REDIS_URL",
          "valueFrom": "<REDIS_URL_SECRET_ARN>"
        }
      ],
      "logConfiguration": {
        "logDriver": "awslogs",
        "options": {
          "awslogs-group": "/ecs/co-ownership-marketplace-production",
          "awslogs-region": "us-east-1",
          "awslogs-stream-prefix": "backend"
        }
      },
      "healthCheck": {
        "command": ["CMD-SHELL", "curl -f http://localhost:8080/health || exit 1"],
        "interval": 30,
        "timeout": 5,
        "retries": 3,
        "startPeriod": 60
      }
    }
  ]
}
EOF

# Register new task definition
aws ecs register-task-definition \
  --cli-input-json file://new-task-definition.json \
  --region us-east-1
```

#### Step 2: Create Green Target Group

```bash
# Create new target group for green environment
aws elbv2 create-target-group \
  --name co-ownership-prod-backend-green \
  --protocol HTTP \
  --port 8080 \
  --vpc-id <VPC_ID> \
  --target-type ip \
  --health-check-enabled \
  --health-check-path /health \
  --health-check-interval-seconds 30 \
  --health-check-timeout-seconds 5 \
  --healthy-threshold-count 2 \
  --unhealthy-threshold-count 3 \
  --region us-east-1
```

#### Step 3: Deploy Green Service

```bash
# Update ECS service with new task definition
aws ecs update-service \
  --cluster co-ownership-marketplace-production-cluster \
  --service co-ownership-marketplace-production-backend \
  --task-definition co-ownership-marketplace-production-backend:<NEW_REVISION> \
  --force-new-deployment \
  --region us-east-1

# Monitor deployment
aws ecs wait services-stable \
  --cluster co-ownership-marketplace-production-cluster \
  --services co-ownership-marketplace-production-backend \
  --region us-east-1
```

### Phase 2: Validation

#### Step 1: Health Checks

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

# Check target group health
aws elbv2 describe-target-health \
  --target-group-arn <GREEN_TARGET_GROUP_ARN> \
  --region us-east-1
```

#### Step 2: Smoke Tests

```bash
# Run smoke tests against green environment
curl -f https://api.example.com/health
curl -f https://api.example.com/api/v1/assets
curl -f https://api.example.com/api/v1/users/me

# Check application logs
aws logs tail /ecs/co-ownership-marketplace-production \
  --follow \
  --filter-pattern "ERROR" \
  --region us-east-1
```

#### Step 3: Performance Validation

```bash
# Monitor CloudWatch metrics
aws cloudwatch get-metric-statistics \
  --namespace AWS/ECS \
  --metric-name CPUUtilization \
  --dimensions Name=ServiceName,Value=co-ownership-marketplace-production-backend \
  --start-time $(date -u -d '5 minutes ago' +%Y-%m-%dT%H:%M:%S) \
  --end-time $(date -u +%Y-%m-%dT%H:%M:%S) \
  --period 60 \
  --statistics Average \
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

### Phase 3: Traffic Shift

#### Step 1: Gradual Traffic Shift (Canary)

```bash
# Shift 10% traffic to green
aws elbv2 modify-listener \
  --listener-arn <LISTENER_ARN> \
  --default-actions Type=forward,ForwardConfig='{
    "TargetGroups": [
      {
        "TargetGroupArn": "<BLUE_TARGET_GROUP_ARN>",
        "Weight": 90
      },
      {
        "TargetGroupArn": "<GREEN_TARGET_GROUP_ARN>",
        "Weight": 10
      }
    ]
  }' \
  --region us-east-1

# Wait 5 minutes and monitor
sleep 300

# Check error rates
aws cloudwatch get-metric-statistics \
  --namespace AWS/ApplicationELB \
  --metric-name HTTPCode_Target_5XX_Count \
  --dimensions Name=LoadBalancer,Value=<ALB_ARN_SUFFIX> \
  --start-time $(date -u -d '5 minutes ago' +%Y-%m-%dT%H:%M:%S) \
  --end-time $(date -u +%Y-%m-%dT%H:%M:%S) \
  --period 60 \
  --statistics Sum \
  --region us-east-1
```

#### Step 2: Increase Traffic (if validation passes)

```bash
# Shift 50% traffic
aws elbv2 modify-listener \
  --listener-arn <LISTENER_ARN> \
  --default-actions Type=forward,ForwardConfig='{
    "TargetGroups": [
      {
        "TargetGroupArn": "<BLUE_TARGET_GROUP_ARN>",
        "Weight": 50
      },
      {
        "TargetGroupArn": "<GREEN_TARGET_GROUP_ARN>",
        "Weight": 50
      }
    ]
  }' \
  --region us-east-1

# Wait 10 minutes and monitor
sleep 600
```

#### Step 3: Complete Traffic Shift

```bash
# Shift 100% traffic to green
aws elbv2 modify-listener \
  --listener-arn <LISTENER_ARN> \
  --default-actions Type=forward,TargetGroupArn=<GREEN_TARGET_GROUP_ARN> \
  --region us-east-1
```

### Phase 4: Post-Deployment

#### Step 1: Monitor for 30 Minutes

```bash
# Continuous monitoring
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

#### Step 2: Decommission Blue Environment

```bash
# Scale down old task definition (after 1 hour of stable operation)
aws ecs update-service \
  --cluster co-ownership-marketplace-production-cluster \
  --service co-ownership-marketplace-production-backend-blue \
  --desired-count 0 \
  --region us-east-1

# Delete old target group (after 24 hours)
aws elbv2 delete-target-group \
  --target-group-arn <BLUE_TARGET_GROUP_ARN> \
  --region us-east-1
```

#### Step 3: Update Documentation

- [ ] Update deployment log
- [ ] Document any issues encountered
- [ ] Update runbook with lessons learned
- [ ] Notify team of successful deployment

## Rollback Procedure

If issues are detected during deployment:

### Immediate Rollback

```bash
# Shift all traffic back to blue
aws elbv2 modify-listener \
  --listener-arn <LISTENER_ARN> \
  --default-actions Type=forward,TargetGroupArn=<BLUE_TARGET_GROUP_ARN> \
  --region us-east-1

# Scale down green environment
aws ecs update-service \
  --cluster co-ownership-marketplace-production-cluster \
  --service co-ownership-marketplace-production-backend \
  --task-definition co-ownership-marketplace-production-backend:<OLD_REVISION> \
  --force-new-deployment \
  --region us-east-1
```

### Post-Rollback

- [ ] Investigate root cause
- [ ] Fix issues in staging
- [ ] Re-test thoroughly
- [ ] Schedule new deployment

## Troubleshooting

### Tasks Not Starting

```bash
# Check task stopped reason
aws ecs describe-tasks \
  --cluster co-ownership-marketplace-production-cluster \
  --tasks <TASK_ID> \
  --region us-east-1 \
  --query 'tasks[0].stoppedReason'

# Check CloudWatch logs
aws logs tail /ecs/co-ownership-marketplace-production \
  --follow \
  --region us-east-1
```

### Health Checks Failing

```bash
# Check target health details
aws elbv2 describe-target-health \
  --target-group-arn <TARGET_GROUP_ARN> \
  --region us-east-1

# Execute command in container
aws ecs execute-command \
  --cluster co-ownership-marketplace-production-cluster \
  --task <TASK_ID> \
  --container backend \
  --interactive \
  --command "curl -v http://localhost:8080/health"
```

### High Error Rates

```bash
# Check application logs for errors
aws logs filter-log-events \
  --log-group-name /ecs/co-ownership-marketplace-production \
  --filter-pattern "ERROR" \
  --start-time $(date -u -d '10 minutes ago' +%s)000 \
  --region us-east-1

# Check database connectivity
aws ecs execute-command \
  --cluster co-ownership-marketplace-production-cluster \
  --task <TASK_ID> \
  --container backend \
  --interactive \
  --command "psql $DATABASE_URL -c 'SELECT 1'"
```

## Success Criteria

- [ ] All tasks healthy
- [ ] Health checks passing
- [ ] Error rate < 0.1%
- [ ] Response time < 500ms (p95)
- [ ] No database errors
- [ ] No customer complaints
- [ ] Monitoring dashboards green

## Contacts

- **On-Call Engineer**: Use PagerDuty
- **DevOps Lead**: devops@example.com
- **CTO**: cto@example.com

## References

- [AWS ECS Blue/Green Deployment](https://docs.aws.amazon.com/AmazonECS/latest/developerguide/deployment-type-bluegreen.html)
- [ALB Target Groups](https://docs.aws.amazon.com/elasticloadbalancing/latest/application/load-balancer-target-groups.html)
- [ECS Task Definitions](https://docs.aws.amazon.com/AmazonECS/latest/developerguide/task_definitions.html)
