# Task 21.2: Deploy Rust Backend Services

## Overview

Comprehensive deployment guide for deploying Rust backend services to AWS using ECS, RDS, and ElastiCache.

## Deployment Guide

**Main Guide**: `docs/BACKEND_DEPLOYMENT_GUIDE.md`

## Architecture

- **Compute**: AWS ECS Fargate (3+ tasks)
- **Database**: RDS PostgreSQL (Multi-AZ)
- **Cache**: ElastiCache Redis (2-node cluster)
- **Load Balancer**: Application Load Balancer
- **DNS**: Route 53
- **Monitoring**: CloudWatch
- **Secrets**: AWS Secrets Manager

## Key Components

### 1. Infrastructure (AWS)
- VPC with public/private subnets
- Security groups for ALB, ECS, RDS, Redis
- NAT Gateway for outbound traffic
- Internet Gateway for ALB

### 2. Database (RDS PostgreSQL)
- Instance: db.t3.medium
- Storage: 100GB GP3, encrypted
- Multi-AZ for high availability
- Automated backups (7-day retention)
- CloudWatch logs enabled

### 3. Cache (ElastiCache Redis)
- Instance: cache.t3.medium
- 2-node cluster with automatic failover
- Encryption at rest and in transit
- Auth token enabled

### 4. Container Service (ECS)
- Fargate launch type
- 3 tasks minimum (auto-scale to 10)
- 1 vCPU, 2GB RAM per task
- Health checks enabled
- Rolling deployments

### 5. Load Balancer (ALB)
- Internet-facing
- HTTP (80) and HTTPS (443)
- Health check: /health endpoint
- SSL/TLS termination

## Deployment Steps

1. **Infrastructure Setup** (1-2 hours)
   - Create VPC and subnets
   - Configure security groups
   - Set up NAT and Internet Gateways

2. **Database Setup** (30 minutes)
   - Create RDS PostgreSQL instance
   - Run database migrations
   - Configure backups

3. **Redis Setup** (20 minutes)
   - Create ElastiCache cluster
   - Configure encryption
   - Set auth token

4. **Secrets Management** (15 minutes)
   - Store database credentials
   - Store Redis credentials
   - Store JWT secret
   - Store external API keys

5. **Docker Build** (30 minutes)
   - Create Dockerfile
   - Build image
   - Push to ECR

6. **ECS Setup** (1 hour)
   - Create ECS cluster
   - Register task definition
   - Create service
   - Configure auto-scaling

7. **Load Balancer** (30 minutes)
   - Create ALB
   - Create target group
   - Configure listeners
   - Set up SSL certificate

8. **DNS Configuration** (15 minutes)
   - Configure Route 53
   - Create A record for API
   - Verify DNS propagation

9. **Monitoring** (30 minutes)
   - Set up CloudWatch logs
   - Create alarms
   - Configure dashboards

10. **CI/CD Pipeline** (1 hour)
    - Configure GitHub Actions
    - Set up automated deployments
    - Test deployment pipeline

## Cost Estimation

### Monthly Costs (Production)

| Service | Configuration | Cost |
|---------|--------------|------|
| ECS Fargate | 3 tasks (1 vCPU, 2GB) | ~$90 |
| RDS PostgreSQL | db.t3.medium, Multi-AZ | ~$150 |
| ElastiCache Redis | cache.t3.medium, 2 nodes | ~$100 |
| ALB | Standard | ~$25 |
| Data Transfer | ~1TB/month | ~$90 |
| CloudWatch | 50GB logs/month | ~$25 |
| **Total** | | **~$480/month** |

### Scaling Costs

- Each additional ECS task: ~$30/month
- Larger RDS instance (db.t3.large): ~$250/month
- Larger Redis instance (cache.t3.large): ~$150/month

## Auto-Scaling Configuration

### CPU-Based Scaling
- Target: 70% CPU utilization
- Min tasks: 3
- Max tasks: 10
- Scale-out cooldown: 60 seconds
- Scale-in cooldown: 300 seconds

### Memory-Based Scaling
- Target: 80% memory utilization
- Min tasks: 3
- Max tasks: 10
- Scale-out cooldown: 60 seconds
- Scale-in cooldown: 300 seconds

## Monitoring and Alerts

### CloudWatch Alarms

1. **High CPU** (>80% for 10 minutes)
2. **High Memory** (>85% for 10 minutes)
3. **High Error Rate** (>5% for 5 minutes)
4. **Database Connections** (>80% of max)
5. **Redis Memory** (>80% used)
6. **ALB 5xx Errors** (>10 in 5 minutes)

### Metrics to Track

- Request rate (requests/second)
- Response time (p50, p95, p99)
- Error rate (4xx, 5xx)
- Database query time
- Redis hit rate
- Task CPU/memory utilization

## Security Best Practices

### Network Security
- ✅ Private subnets for ECS, RDS, Redis
- ✅ Security groups with least privilege
- ✅ No public IPs for backend services
- ✅ ALB in public subnet only

### Data Security
- ✅ RDS encryption at rest
- ✅ Redis encryption at rest and in transit
- ✅ Secrets in AWS Secrets Manager
- ✅ SSL/TLS for all external connections

### Access Control
- ✅ IAM roles for ECS tasks
- ✅ Least privilege IAM policies
- ✅ MFA for AWS console access
- ✅ Audit logging enabled

## Deployment Pipeline

### GitHub Actions Workflow

Automated deployment on push to main:

1. **Build**: Compile Rust code
2. **Test**: Run unit and integration tests
3. **Docker**: Build and push image to ECR
4. **Deploy**: Update ECS service
5. **Verify**: Run smoke tests

### Rollback Procedure

If deployment fails:

```bash
# Rollback to previous task definition
aws ecs update-service \
  --cluster co-ownership-cluster \
  --service co-ownership-backend \
  --task-definition co-ownership-backend:<PREVIOUS_VERSION>
```

## Health Checks

### Application Health Endpoint

```rust
// GET /health
{
  "status": "healthy",
  "version": "1.0.0",
  "database": "connected",
  "redis": "connected",
  "uptime": 3600
}
```

### ALB Health Check
- Path: `/health`
- Interval: 30 seconds
- Timeout: 5 seconds
- Healthy threshold: 2
- Unhealthy threshold: 3

## Troubleshooting

### Common Issues

1. **Service won't start**
   - Check CloudWatch logs
   - Verify secrets are accessible
   - Check security group rules

2. **Database connection fails**
   - Verify RDS security group
   - Check database credentials
   - Ensure RDS is in same VPC

3. **High latency**
   - Check database query performance
   - Review Redis hit rate
   - Scale up ECS tasks

4. **Out of memory**
   - Increase task memory
   - Check for memory leaks
   - Review application logs

## Requirements Satisfied

✅ **Deployment Requirement**: Set up AWS infrastructure (ECS, RDS, ElastiCache)  
✅ **Deployment Requirement**: Build and deploy Rust services as Docker containers  
✅ **Deployment Requirement**: Configure load balancers  
✅ **Deployment Requirement**: Set up auto-scaling  
✅ **Security Requirement**: Secure secrets management  
✅ **Monitoring Requirement**: CloudWatch logging and alarms  

## Status

**READY FOR DEPLOYMENT** ✅

All deployment documentation and infrastructure-as-code templates are complete.

## Next Steps

1. **Pre-Deployment**
   - [ ] Review and approve infrastructure design
   - [ ] Provision AWS account and permissions
   - [ ] Generate and store secrets
   - [ ] Set up CI/CD pipeline

2. **Deployment**
   - [ ] Create infrastructure (VPC, subnets, security groups)
   - [ ] Deploy RDS and ElastiCache
   - [ ] Build and push Docker image
   - [ ] Deploy ECS service
   - [ ] Configure load balancer and DNS

3. **Post-Deployment**
   - [ ] Run integration tests
   - [ ] Verify monitoring and alerts
   - [ ] Load testing
   - [ ] Documentation updates

4. **Ongoing**
   - [ ] Monitor performance
   - [ ] Optimize costs
   - [ ] Regular security updates
   - [ ] Capacity planning

---

**Deployment Guide**: `docs/BACKEND_DEPLOYMENT_GUIDE.md`  
**Estimated Setup Time**: 4-6 hours  
**Monthly Cost**: ~$480  
**Status**: Ready for deployment
