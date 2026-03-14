# Backend Services Deployment Guide

## Overview

This guide covers deploying the Rust backend services to AWS using ECS (Elastic Container Service), RDS (PostgreSQL), and ElastiCache (Redis).

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                         AWS Cloud                            │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  ┌──────────────┐         ┌──────────────┐                  │
│  │   Route 53   │────────▶│     ALB      │                  │
│  │     DNS      │         │Load Balancer │                  │
│  └──────────────┘         └──────┬───────┘                  │
│                                   │                          │
│                    ┌──────────────┼──────────────┐          │
│                    │              │              │          │
│              ┌─────▼────┐   ┌────▼─────┐  ┌────▼─────┐    │
│              │   ECS    │   │   ECS    │  │   ECS    │    │
│              │ Task 1   │   │ Task 2   │  │ Task 3   │    │
│              │(Backend) │   │(Backend) │  │(Backend) │    │
│              └─────┬────┘   └────┬─────┘  └────┬─────┘    │
│                    │             │             │          │
│              ┌─────┴─────────────┴─────────────┘          │
│              │                                             │
│         ┌────▼────┐                    ┌────────┐         │
│         │   RDS   │                    │ Redis  │         │
│         │PostgreSQL│                   │ElastiCache│      │
│         └─────────┘                    └────────┘         │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

## Prerequisites

### AWS Account Setup

- [ ] AWS account with appropriate permissions
- [ ] AWS CLI installed and configured
- [ ] Docker installed locally
- [ ] ECR repository created
- [ ] VPC and subnets configured
- [ ] Security groups configured

### Required Services

1. **ECS Cluster** - Container orchestration
2. **RDS PostgreSQL** - Database
3. **ElastiCache Redis** - Session store and cache
4. **Application Load Balancer** - Traffic distribution
5. **Route 53** - DNS management
6. **CloudWatch** - Logging and monitoring
7. **Secrets Manager** - Secure configuration storage

## Step 1: Infrastructure Setup

### Create VPC and Subnets

```bash
# Create VPC
aws ec2 create-vpc \
  --cidr-block 10.0.0.0/16 \
  --tag-specifications 'ResourceType=vpc,Tags=[{Key=Name,Value=co-ownership-vpc}]'

# Create public subnets (for ALB)
aws ec2 create-subnet \
  --vpc-id <VPC_ID> \
  --cidr-block 10.0.1.0/24 \
  --availability-zone us-east-1a

aws ec2 create-subnet \
  --vpc-id <VPC_ID> \
  --cidr-block 10.0.2.0/24 \
  --availability-zone us-east-1b

# Create private subnets (for ECS, RDS, Redis)
aws ec2 create-subnet \
  --vpc-id <VPC_ID> \
  --cidr-block 10.0.10.0/24 \
  --availability-zone us-east-1a

aws ec2 create-subnet \
  --vpc-id <VPC_ID> \
  --cidr-block 10.0.11.0/24 \
  --availability-zone us-east-1b
```

### Create Security Groups

```bash
# ALB security group (allow HTTP/HTTPS)
aws ec2 create-security-group \
  --group-name co-ownership-alb-sg \
  --description "Security group for ALB" \
  --vpc-id <VPC_ID>

aws ec2 authorize-security-group-ingress \
  --group-id <ALB_SG_ID> \
  --protocol tcp \
  --port 80 \
  --cidr 0.0.0.0/0

aws ec2 authorize-security-group-ingress \
  --group-id <ALB_SG_ID> \
  --protocol tcp \
  --port 443 \
  --cidr 0.0.0.0/0

# ECS security group (allow traffic from ALB)
aws ec2 create-security-group \
  --group-name co-ownership-ecs-sg \
  --description "Security group for ECS tasks" \
  --vpc-id <VPC_ID>

aws ec2 authorize-security-group-ingress \
  --group-id <ECS_SG_ID> \
  --protocol tcp \
  --port 8080 \
  --source-group <ALB_SG_ID>

# RDS security group (allow traffic from ECS)
aws ec2 create-security-group \
  --group-name co-ownership-rds-sg \
  --description "Security group for RDS" \
  --vpc-id <VPC_ID>

aws ec2 authorize-security-group-ingress \
  --group-id <RDS_SG_ID> \
  --protocol tcp \
  --port 5432 \
  --source-group <ECS_SG_ID>

# Redis security group (allow traffic from ECS)
aws ec2 create-security-group \
  --group-name co-ownership-redis-sg \
  --description "Security group for Redis" \
  --vpc-id <VPC_ID>

aws ec2 authorize-security-group-ingress \
  --group-id <REDIS_SG_ID> \
  --protocol tcp \
  --port 6379 \
  --source-group <ECS_SG_ID>
```

## Step 2: Database Setup (RDS PostgreSQL)

### Create RDS Instance

```bash
# Create DB subnet group
aws rds create-db-subnet-group \
  --db-subnet-group-name co-ownership-db-subnet \
  --db-subnet-group-description "Subnet group for RDS" \
  --subnet-ids <PRIVATE_SUBNET_1> <PRIVATE_SUBNET_2>

# Create RDS instance
aws rds create-db-instance \
  --db-instance-identifier co-ownership-db \
  --db-instance-class db.t3.medium \
  --engine postgres \
  --engine-version 15.4 \
  --master-username postgres \
  --master-user-password <SECURE_PASSWORD> \
  --allocated-storage 100 \
  --storage-type gp3 \
  --storage-encrypted \
  --vpc-security-group-ids <RDS_SG_ID> \
  --db-subnet-group-name co-ownership-db-subnet \
  --backup-retention-period 7 \
  --preferred-backup-window "03:00-04:00" \
  --preferred-maintenance-window "mon:04:00-mon:05:00" \
  --multi-az \
  --publicly-accessible false \
  --enable-cloudwatch-logs-exports '["postgresql"]'

# Wait for instance to be available
aws rds wait db-instance-available \
  --db-instance-identifier co-ownership-db

# Get endpoint
aws rds describe-db-instances \
  --db-instance-identifier co-ownership-db \
  --query 'DBInstances[0].Endpoint.Address'
```

### Run Migrations

```bash
# Set DATABASE_URL
export DATABASE_URL="postgresql://postgres:<PASSWORD>@<RDS_ENDPOINT>:5432/co_ownership"

# Run migrations
cd backend
sqlx database create
sqlx migrate run
```

## Step 3: Redis Setup (ElastiCache)

### Create Redis Cluster

```bash
# Create subnet group
aws elasticache create-cache-subnet-group \
  --cache-subnet-group-name co-ownership-redis-subnet \
  --cache-subnet-group-description "Subnet group for Redis" \
  --subnet-ids <PRIVATE_SUBNET_1> <PRIVATE_SUBNET_2>

# Create Redis cluster
aws elasticache create-replication-group \
  --replication-group-id co-ownership-redis \
  --replication-group-description "Redis cluster for sessions" \
  --engine redis \
  --engine-version 7.0 \
  --cache-node-type cache.t3.medium \
  --num-cache-clusters 2 \
  --automatic-failover-enabled \
  --cache-subnet-group-name co-ownership-redis-subnet \
  --security-group-ids <REDIS_SG_ID> \
  --at-rest-encryption-enabled \
  --transit-encryption-enabled \
  --auth-token <REDIS_AUTH_TOKEN>

# Wait for cluster to be available
aws elasticache wait replication-group-available \
  --replication-group-id co-ownership-redis

# Get endpoint
aws elasticache describe-replication-groups \
  --replication-group-id co-ownership-redis \
  --query 'ReplicationGroups[0].NodeGroups[0].PrimaryEndpoint.Address'
```

## Step 4: Secrets Management

### Store Secrets in AWS Secrets Manager

```bash
# Create secret for database
aws secretsmanager create-secret \
  --name co-ownership/database \
  --secret-string '{
    "username": "postgres",
    "password": "<DB_PASSWORD>",
    "host": "<RDS_ENDPOINT>",
    "port": "5432",
    "database": "co_ownership"
  }'

# Create secret for Redis
aws secretsmanager create-secret \
  --name co-ownership/redis \
  --secret-string '{
    "host": "<REDIS_ENDPOINT>",
    "port": "6379",
    "auth_token": "<REDIS_AUTH_TOKEN>"
  }'

# Create secret for JWT
aws secretsmanager create-secret \
  --name co-ownership/jwt \
  --secret-string '{
    "secret": "<JWT_SECRET>"
  }'

# Create secret for external services
aws secretsmanager create-secret \
  --name co-ownership/external-services \
  --secret-string '{
    "sumsub_api_key": "<SUMSUB_KEY>",
    "chainalysis_api_key": "<CHAINALYSIS_KEY>",
    "ipfs_api_url": "<IPFS_URL>"
  }'
```

## Step 5: Build and Push Docker Image

### Create Dockerfile

```dockerfile
# backend/Dockerfile
FROM rust:1.75 as builder

WORKDIR /app
COPY . .

# Build release binary
RUN cargo build --release

# Runtime image
FROM debian:bookworm-slim

# Install dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    libpq5 \
    && rm -rf /var/lib/apt/lists/*

# Copy binary
COPY --from=builder /app/target/release/backend /usr/local/bin/backend

# Expose port
EXPOSE 8080

# Run
CMD ["backend"]
```

### Build and Push

```bash
# Login to ECR
aws ecr get-login-password --region us-east-1 | \
  docker login --username AWS --password-stdin <AWS_ACCOUNT_ID>.dkr.ecr.us-east-1.amazonaws.com

# Create ECR repository
aws ecr create-repository \
  --repository-name co-ownership/backend \
  --image-scanning-configuration scanOnPush=true

# Build image
cd backend
docker build -t co-ownership/backend:latest .

# Tag image
docker tag co-ownership/backend:latest \
  <AWS_ACCOUNT_ID>.dkr.ecr.us-east-1.amazonaws.com/co-ownership/backend:latest

# Push image
docker push <AWS_ACCOUNT_ID>.dkr.ecr.us-east-1.amazonaws.com/co-ownership/backend:latest
```

## Step 6: ECS Setup

### Create ECS Cluster

```bash
# Create cluster
aws ecs create-cluster \
  --cluster-name co-ownership-cluster \
  --capacity-providers FARGATE FARGATE_SPOT \
  --default-capacity-provider-strategy \
    capacityProvider=FARGATE,weight=1 \
    capacityProvider=FARGATE_SPOT,weight=4
```

### Create Task Definition

```json
{
  "family": "co-ownership-backend",
  "networkMode": "awsvpc",
  "requiresCompatibilities": ["FARGATE"],
  "cpu": "1024",
  "memory": "2048",
  "executionRoleArn": "arn:aws:iam::<ACCOUNT_ID>:role/ecsTaskExecutionRole",
  "taskRoleArn": "arn:aws:iam::<ACCOUNT_ID>:role/ecsTaskRole",
  "containerDefinitions": [
    {
      "name": "backend",
      "image": "<AWS_ACCOUNT_ID>.dkr.ecr.us-east-1.amazonaws.com/co-ownership/backend:latest",
      "portMappings": [
        {
          "containerPort": 8080,
          "protocol": "tcp"
        }
      ],
      "environment": [
        {
          "name": "RUST_LOG",
          "value": "info"
        },
        {
          "name": "PORT",
          "value": "8080"
        }
      ],
      "secrets": [
        {
          "name": "DATABASE_URL",
          "valueFrom": "arn:aws:secretsmanager:us-east-1:<ACCOUNT_ID>:secret:co-ownership/database"
        },
        {
          "name": "REDIS_URL",
          "valueFrom": "arn:aws:secretsmanager:us-east-1:<ACCOUNT_ID>:secret:co-ownership/redis"
        },
        {
          "name": "JWT_SECRET",
          "valueFrom": "arn:aws:secretsmanager:us-east-1:<ACCOUNT_ID>:secret:co-ownership/jwt"
        }
      ],
      "logConfiguration": {
        "logDriver": "awslogs",
        "options": {
          "awslogs-group": "/ecs/co-ownership-backend",
          "awslogs-region": "us-east-1",
          "awslogs-stream-prefix": "ecs"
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
```

### Register Task Definition

```bash
aws ecs register-task-definition \
  --cli-input-json file://task-definition.json
```

## Step 7: Load Balancer Setup

### Create Application Load Balancer

```bash
# Create ALB
aws elbv2 create-load-balancer \
  --name co-ownership-alb \
  --subnets <PUBLIC_SUBNET_1> <PUBLIC_SUBNET_2> \
  --security-groups <ALB_SG_ID> \
  --scheme internet-facing \
  --type application \
  --ip-address-type ipv4

# Create target group
aws elbv2 create-target-group \
  --name co-ownership-tg \
  --protocol HTTP \
  --port 8080 \
  --vpc-id <VPC_ID> \
  --target-type ip \
  --health-check-path /health \
  --health-check-interval-seconds 30 \
  --health-check-timeout-seconds 5 \
  --healthy-threshold-count 2 \
  --unhealthy-threshold-count 3

# Create listener (HTTP)
aws elbv2 create-listener \
  --load-balancer-arn <ALB_ARN> \
  --protocol HTTP \
  --port 80 \
  --default-actions Type=forward,TargetGroupArn=<TG_ARN>

# Create listener (HTTPS) - after SSL certificate
aws elbv2 create-listener \
  --load-balancer-arn <ALB_ARN> \
  --protocol HTTPS \
  --port 443 \
  --certificates CertificateArn=<CERT_ARN> \
  --default-actions Type=forward,TargetGroupArn=<TG_ARN>
```

## Step 8: Create ECS Service

```bash
aws ecs create-service \
  --cluster co-ownership-cluster \
  --service-name co-ownership-backend \
  --task-definition co-ownership-backend:1 \
  --desired-count 3 \
  --launch-type FARGATE \
  --platform-version LATEST \
  --network-configuration "awsvpcConfiguration={
    subnets=[<PRIVATE_SUBNET_1>,<PRIVATE_SUBNET_2>],
    securityGroups=[<ECS_SG_ID>],
    assignPublicIp=DISABLED
  }" \
  --load-balancers "targetGroupArn=<TG_ARN>,containerName=backend,containerPort=8080" \
  --health-check-grace-period-seconds 60 \
  --deployment-configuration "maximumPercent=200,minimumHealthyPercent=100" \
  --enable-execute-command
```

## Step 9: Auto Scaling

### Configure Auto Scaling

```bash
# Register scalable target
aws application-autoscaling register-scalable-target \
  --service-namespace ecs \
  --resource-id service/co-ownership-cluster/co-ownership-backend \
  --scalable-dimension ecs:service:DesiredCount \
  --min-capacity 3 \
  --max-capacity 10

# Create scaling policy (CPU)
aws application-autoscaling put-scaling-policy \
  --service-namespace ecs \
  --resource-id service/co-ownership-cluster/co-ownership-backend \
  --scalable-dimension ecs:service:DesiredCount \
  --policy-name cpu-scaling \
  --policy-type TargetTrackingScaling \
  --target-tracking-scaling-policy-configuration '{
    "TargetValue": 70.0,
    "PredefinedMetricSpecification": {
      "PredefinedMetricType": "ECSServiceAverageCPUUtilization"
    },
    "ScaleInCooldown": 300,
    "ScaleOutCooldown": 60
  }'

# Create scaling policy (Memory)
aws application-autoscaling put-scaling-policy \
  --service-namespace ecs \
  --resource-id service/co-ownership-cluster/co-ownership-backend \
  --scalable-dimension ecs:service:DesiredCount \
  --policy-name memory-scaling \
  --policy-type TargetTrackingScaling \
  --target-tracking-scaling-policy-configuration '{
    "TargetValue": 80.0,
    "PredefinedMetricSpecification": {
      "PredefinedMetricType": "ECSServiceAverageMemoryUtilization"
    },
    "ScaleInCooldown": 300,
    "ScaleOutCooldown": 60
  }'
```

## Step 10: DNS Configuration

### Configure Route 53

```bash
# Create hosted zone (if not exists)
aws route53 create-hosted-zone \
  --name co-ownership-marketplace.com \
  --caller-reference $(date +%s)

# Create A record for API
aws route53 change-resource-record-sets \
  --hosted-zone-id <ZONE_ID> \
  --change-batch '{
    "Changes": [{
      "Action": "CREATE",
      "ResourceRecordSet": {
        "Name": "api.co-ownership-marketplace.com",
        "Type": "A",
        "AliasTarget": {
          "HostedZoneId": "<ALB_HOSTED_ZONE_ID>",
          "DNSName": "<ALB_DNS_NAME>",
          "EvaluateTargetHealth": true
        }
      }
    }]
  }'
```

## Step 11: Monitoring and Logging

### CloudWatch Log Groups

```bash
# Create log group
aws logs create-log-group \
  --log-group-name /ecs/co-ownership-backend

# Set retention
aws logs put-retention-policy \
  --log-group-name /ecs/co-ownership-backend \
  --retention-in-days 30
```

### CloudWatch Alarms

```bash
# High CPU alarm
aws cloudwatch put-metric-alarm \
  --alarm-name co-ownership-high-cpu \
  --alarm-description "Alert when CPU exceeds 80%" \
  --metric-name CPUUtilization \
  --namespace AWS/ECS \
  --statistic Average \
  --period 300 \
  --evaluation-periods 2 \
  --threshold 80 \
  --comparison-operator GreaterThanThreshold \
  --dimensions Name=ServiceName,Value=co-ownership-backend Name=ClusterName,Value=co-ownership-cluster

# High memory alarm
aws cloudwatch put-metric-alarm \
  --alarm-name co-ownership-high-memory \
  --alarm-description "Alert when memory exceeds 85%" \
  --metric-name MemoryUtilization \
  --namespace AWS/ECS \
  --statistic Average \
  --period 300 \
  --evaluation-periods 2 \
  --threshold 85 \
  --comparison-operator GreaterThanThreshold \
  --dimensions Name=ServiceName,Value=co-ownership-backend Name=ClusterName,Value=co-ownership-cluster
```

## Step 12: Deployment Pipeline

### GitHub Actions Workflow

```yaml
# .github/workflows/deploy-backend.yml
name: Deploy Backend

on:
  push:
    branches: [main]
    paths:
      - 'backend/**'

jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Configure AWS credentials
        uses: aws-actions/configure-aws-credentials@v2
        with:
          aws-access-key-id: ${{ secrets.AWS_ACCESS_KEY_ID }}
          aws-secret-access-key: ${{ secrets.AWS_SECRET_ACCESS_KEY }}
          aws-region: us-east-1
      
      - name: Login to Amazon ECR
        id: login-ecr
        uses: aws-actions/amazon-ecr-login@v1
      
      - name: Build, tag, and push image
        env:
          ECR_REGISTRY: ${{ steps.login-ecr.outputs.registry }}
          ECR_REPOSITORY: co-ownership/backend
          IMAGE_TAG: ${{ github.sha }}
        run: |
          cd backend
          docker build -t $ECR_REGISTRY/$ECR_REPOSITORY:$IMAGE_TAG .
          docker push $ECR_REGISTRY/$ECR_REPOSITORY:$IMAGE_TAG
          docker tag $ECR_REGISTRY/$ECR_REPOSITORY:$IMAGE_TAG $ECR_REGISTRY/$ECR_REPOSITORY:latest
          docker push $ECR_REGISTRY/$ECR_REPOSITORY:latest
      
      - name: Update ECS service
        run: |
          aws ecs update-service \
            --cluster co-ownership-cluster \
            --service co-ownership-backend \
            --force-new-deployment
```

## Cost Estimation

### Monthly Costs (Production)

| Service | Configuration | Monthly Cost |
|---------|--------------|--------------|
| ECS Fargate | 3 tasks (1 vCPU, 2GB RAM) | ~$90 |
| RDS PostgreSQL | db.t3.medium, Multi-AZ | ~$150 |
| ElastiCache Redis | cache.t3.medium, 2 nodes | ~$100 |
| Application Load Balancer | Standard | ~$25 |
| Data Transfer | ~1TB/month | ~$90 |
| CloudWatch Logs | 50GB/month | ~$25 |
| **Total** | | **~$480/month** |

## Troubleshooting

### Service Won't Start

```bash
# Check service events
aws ecs describe-services \
  --cluster co-ownership-cluster \
  --services co-ownership-backend

# Check task logs
aws logs tail /ecs/co-ownership-backend --follow
```

### Database Connection Issues

```bash
# Test connection from ECS task
aws ecs execute-command \
  --cluster co-ownership-cluster \
  --task <TASK_ID> \
  --container backend \
  --interactive \
  --command "/bin/bash"

# Inside container
psql $DATABASE_URL
```

### High Latency

```bash
# Check ALB metrics
aws cloudwatch get-metric-statistics \
  --namespace AWS/ApplicationELB \
  --metric-name TargetResponseTime \
  --dimensions Name=LoadBalancer,Value=<ALB_NAME> \
  --start-time 2024-01-01T00:00:00Z \
  --end-time 2024-01-01T23:59:59Z \
  --period 300 \
  --statistics Average
```

## Deployment Checklist

- [ ] VPC and subnets created
- [ ] Security groups configured
- [ ] RDS PostgreSQL deployed
- [ ] ElastiCache Redis deployed
- [ ] Secrets stored in Secrets Manager
- [ ] Docker image built and pushed to ECR
- [ ] ECS cluster created
- [ ] Task definition registered
- [ ] Application Load Balancer created
- [ ] ECS service created
- [ ] Auto scaling configured
- [ ] DNS configured in Route 53
- [ ] CloudWatch logging enabled
- [ ] CloudWatch alarms configured
- [ ] Deployment pipeline configured
- [ ] Health checks passing
- [ ] Integration tests passed

---

**Status**: Ready for deployment  
**Estimated Setup Time**: 4-6 hours  
**Monthly Cost**: ~$480
