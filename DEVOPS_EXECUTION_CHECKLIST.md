# DevOps Execution Checklist

**Date**: March 7, 2026  
**Status**: Ready for Execution

This checklist guides you through executing the DevOps implementation step-by-step.

---

## Pre-Execution Preparation

### ☐ 1. Gather Required Information

Before starting, collect:

- [ ] AWS Account ID (or create new account)
- [ ] AWS Access Key ID and Secret Access Key
- [ ] Email address for alerts
- [ ] Strong passwords for:
  - Database master password
  - Redis auth token
  - JWT secret
- [ ] Datadog API key (optional, can use placeholder initially)

### ☐ 2. Install Chocolatey (if not installed)

```powershell
Set-ExecutionPolicy Bypass -Scope Process -Force
[System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072
iex ((New-Object System.Net.WebClient).DownloadString('https://community.chocolatey.org/install.ps1'))
```

---

## Phase 1: Prerequisites Check (15 minutes)

### ☐ Step 1: Run Prerequisites Check

```powershell
.\scripts\check-prerequisites.ps1
```

**Expected Output**: All checks should pass with green checkmarks

### ☐ Step 2: Install Missing Tools

If any tools are missing, install them:

```powershell
# Install all at once
choco install terraform awscli docker-desktop git -y

# Or install individually as needed
choco install terraform -y
choco install awscli -y
choco install docker-desktop -y
```

**After installing Docker Desktop**:
- Start Docker Desktop from Start Menu
- Wait for Docker to fully start (whale icon in system tray)

### ☐ Step 3: Configure AWS Credentials

```powershell
aws configure
```

Enter when prompted:
- AWS Access Key ID: `[YOUR_ACCESS_KEY]`
- AWS Secret Access Key: `[YOUR_SECRET_KEY]`
- Default region: `us-east-1`
- Default output format: `json`

**Verify configuration**:
```powershell
aws sts get-caller-identity
```

Should show your AWS account ID and user ARN.

---

## Phase 2: AWS Backend Setup (10 minutes)

### ☐ Step 4: Run Backend Setup Script

```powershell
.\scripts\setup-aws-backend.ps1
```

**What this creates**:
- S3 bucket: `co-ownership-terraform-state`
- DynamoDB table: `terraform-state-lock`
- ECR repository: `co-ownership-marketplace`

**Expected Output**: All resources created with green checkmarks

**If script fails**:
- Check AWS credentials are valid
- Ensure you have AdministratorAccess permissions
- Check if resources already exist (script handles this)

---

## Phase 3: Docker Image Build (20 minutes)

### ☐ Step 5: Build Docker Image

```powershell
# Build the image (takes 10-15 minutes first time)
docker build -t co-ownership-marketplace:latest .
```

**Monitor progress**: You'll see each Dockerfile step executing

**If build fails**:
- Ensure Docker Desktop is running
- Check you have enough disk space (need ~5GB)
- Review error messages for missing dependencies

### ☐ Step 6: Push Image to ECR

```powershell
# Get your AWS account ID
$AWS_ACCOUNT_ID = (aws sts get-caller-identity --query Account --output text)
Write-Host "AWS Account ID: $AWS_ACCOUNT_ID"

# Login to ECR
aws ecr get-login-password --region us-east-1 | docker login --username AWS --password-stdin "$AWS_ACCOUNT_ID.dkr.ecr.us-east-1.amazonaws.com"

# Tag the image
docker tag co-ownership-marketplace:latest "$AWS_ACCOUNT_ID.dkr.ecr.us-east-1.amazonaws.com/co-ownership-marketplace:latest"

# Push to ECR (takes 5-10 minutes)
docker push "$AWS_ACCOUNT_ID.dkr.ecr.us-east-1.amazonaws.com/co-ownership-marketplace:latest"
```

**Verify push**:
```powershell
aws ecr describe-images --repository-name co-ownership-marketplace --region us-east-1
```

---

## Phase 4: Development Environment Deployment (45 minutes)

### ☐ Step 7: Create Development Environment Directory

```powershell
# Create dev environment directory if it doesn't exist
New-Item -ItemType Directory -Force -Path terraform/environments/dev
```

### ☐ Step 8: Create Terraform Variables File

Create `terraform/environments/dev/terraform.tfvars`:

```hcl
project_name = "co-ownership-marketplace"
environment  = "dev"

# Database Configuration
db_master_password = "REPLACE_WITH_STRONG_PASSWORD_123!"

# Redis Configuration
redis_auth_token = "REPLACE_WITH_STRONG_TOKEN_456!"

# Application Secrets
jwt_secret = "REPLACE_WITH_JWT_SECRET_789!"

# Monitoring (use placeholder for now)
datadog_api_key = "placeholder_get_from_datadog_later"

# Container Image (replace 123456789012 with your AWS account ID)
container_image = "123456789012.dkr.ecr.us-east-1.amazonaws.com/co-ownership-marketplace:latest"

# Alerts
alert_email = "your-email@example.com"

# Resource Sizing (smaller for dev)
db_instance_class    = "db.t3.small"
redis_node_type      = "cache.t3.micro"
ecs_cpu              = 512
ecs_memory           = 1024
ecs_desired_count    = 1
ecs_min_capacity     = 1
ecs_max_capacity     = 3
```

**IMPORTANT**: Replace:
- `REPLACE_WITH_STRONG_PASSWORD_123!` with a strong password
- `REPLACE_WITH_STRONG_TOKEN_456!` with a strong token
- `REPLACE_WITH_JWT_SECRET_789!` with a strong secret
- `123456789012` with your actual AWS account ID
- `your-email@example.com` with your email

**Password Requirements**:
- At least 16 characters
- Mix of uppercase, lowercase, numbers, special characters
- No dictionary words

### ☐ Step 9: Initialize Terraform

```powershell
cd terraform/environments/dev
terraform init
```

**Expected Output**:
- Backend initialized successfully
- Provider plugins downloaded
- Terraform initialized message

### ☐ Step 10: Review Terraform Plan

```powershell
terraform plan -out=tfplan
```

**Review the plan carefully**:
- Check resource counts (should create ~40-50 resources)
- Verify VPC CIDR blocks
- Check instance types match your tfvars
- Ensure no unexpected deletions

**Save the plan output** for reference.

### ☐ Step 11: Apply Infrastructure

```powershell
terraform apply tfplan
```

**This takes 30-40 minutes**. Terraform will create:
- VPC with subnets across 3 AZs
- RDS PostgreSQL database (Multi-AZ)
- ElastiCache Redis cluster
- Application Load Balancer
- ECS Fargate cluster and service
- Security groups
- Secrets Manager secrets
- CloudWatch alarms
- SNS topics

**Monitor progress**: Terraform shows each resource as it's created

**If apply fails**:
- Check error message carefully
- Common issues:
  - AWS service limits reached
  - IAM permissions insufficient
  - Resource name conflicts
- Fix the issue and run `terraform apply` again (it's idempotent)

### ☐ Step 12: Save Terraform Outputs

```powershell
terraform output > dev-outputs.txt
```

**Important outputs**:
- `alb_dns_name` - Your application URL
- `rds_endpoint` - Database endpoint
- `redis_endpoint` - Redis endpoint
- `ecs_cluster_name` - ECS cluster name
- `ecs_service_name` - ECS service name

---

## Phase 5: Verification (10 minutes)

### ☐ Step 13: Check ALB Health

```powershell
$ALB_DNS = terraform output -raw alb_dns_name
Write-Host "ALB DNS: $ALB_DNS"

# Test health endpoint
curl "http://$ALB_DNS/health"
```

**Expected**: 200 OK response

### ☐ Step 14: Check ECS Tasks

```powershell
aws ecs list-tasks `
  --cluster co-ownership-marketplace-dev-cluster `
  --region us-east-1
```

**Expected**: At least 1 running task

**Get task details**:
```powershell
$TASK_ARN = (aws ecs list-tasks --cluster co-ownership-marketplace-dev-cluster --region us-east-1 --query 'taskArns[0]' --output text)
aws ecs describe-tasks --cluster co-ownership-marketplace-dev-cluster --tasks $TASK_ARN --region us-east-1
```

### ☐ Step 15: Check RDS Status

```powershell
aws rds describe-db-instances `
  --db-instance-identifier co-ownership-marketplace-dev-postgres `
  --region us-east-1 `
  --query 'DBInstances[0].DBInstanceStatus'
```

**Expected**: "available"

### ☐ Step 16: Check CloudWatch Logs

```powershell
# View recent application logs
aws logs tail /ecs/co-ownership-marketplace-dev `
  --since 10m `
  --region us-east-1
```

**Look for**:
- Application startup messages
- No critical errors
- Database connection successful

---

## Phase 6: Database Migrations (15 minutes)

### ☐ Step 17: Connect to ECS Task

```powershell
# Get task ID
$TASK_ID = (aws ecs list-tasks `
  --cluster co-ownership-marketplace-dev-cluster `
  --service-name co-ownership-marketplace-dev-backend `
  --region us-east-1 `
  --query 'taskArns[0]' `
  --output text)

Write-Host "Task ID: $TASK_ID"

# Connect to task (requires ECS Exec enabled)
aws ecs execute-command `
  --cluster co-ownership-marketplace-dev-cluster `
  --task $TASK_ID `
  --container backend `
  --interactive `
  --command "/bin/bash" `
  --region us-east-1
```

**If ECS Exec fails**:
- ECS Exec might not be enabled on the task definition
- Alternative: Run migrations from local machine with port forwarding

### ☐ Step 18: Run Migrations

Inside the container:

```bash
cd /app
./scripts/migrate.sh
exit
```

**Expected**: All migrations run successfully

---

## Phase 7: Application Testing (10 minutes)

### ☐ Step 19: Test User Registration

```powershell
$ALB_DNS = terraform output -raw alb_dns_name

# Register a test user
$body = @{
    email = "test@example.com"
    password = "TestPassword123!"
    full_name = "Test User"
} | ConvertTo-Json

Invoke-RestMethod -Uri "http://$ALB_DNS/api/v1/users/register" `
  -Method Post `
  -Body $body `
  -ContentType "application/json"
```

**Expected**: User created successfully

### ☐ Step 20: Test Asset Listing

```powershell
Invoke-RestMethod -Uri "http://$ALB_DNS/api/v1/assets" -Method Get
```

**Expected**: Empty array or list of assets

---

## Phase 8: Monitoring Setup (10 minutes)

### ☐ Step 21: Check CloudWatch Alarms

```powershell
aws cloudwatch describe-alarms `
  --region us-east-1 `
  --query 'MetricAlarms[?starts_with(AlarmName, `co-ownership-marketplace-dev`)]'
```

**Expected**: Multiple alarms created (CPU, memory, errors, etc.)

### ☐ Step 22: Set Up Billing Alerts

1. Go to AWS Console → Billing → Budgets
2. Click "Create Budget"
3. Select "Cost budget"
4. Set amount: $300/month for dev
5. Add email notification at 80% and 100%
6. Create budget

---

## Phase 9: Cost Monitoring (5 minutes)

### ☐ Step 23: Check Current Costs

```powershell
# Get cost estimate for last 7 days
aws ce get-cost-and-usage `
  --time-period Start=2026-03-01,End=2026-03-07 `
  --granularity DAILY `
  --metrics BlendedCost `
  --region us-east-1
```

**Expected Dev Environment Cost**: ~$200/month (~$7/day)

---

## Success Criteria

✅ All prerequisites installed and verified  
✅ AWS backend (S3 + DynamoDB) created  
✅ Docker image built and pushed to ECR  
✅ Development environment deployed  
✅ All Terraform resources created successfully  
✅ ECS tasks running  
✅ RDS database available  
✅ Application accessible via ALB  
✅ Health checks passing  
✅ Database migrations completed  
✅ CloudWatch alarms configured  
✅ Billing alerts set up  

---

## Next Steps

After dev environment is working:

1. **Deploy Staging Environment**:
   - Copy `terraform/environments/dev/terraform.tfvars` to `terraform/environments/staging/`
   - Update values for staging (larger instance sizes)
   - Run `terraform init`, `terraform plan`, `terraform apply`

2. **Deploy Production Environment**:
   - Use `terraform/environments/production/terraform.tfvars.example` as template
   - Use production-grade passwords and configuration
   - Review plan very carefully before applying
   - Run `terraform init`, `terraform plan`, `terraform apply`

3. **Set Up Datadog Monitoring**:
   - Sign up at https://www.datadoghq.com/
   - Get API key
   - Update `terraform.tfvars` with real Datadog API key
   - Run `terraform apply` to update

4. **Configure CI/CD**:
   - Update `.github/workflows/deploy.yml` with AWS credentials
   - Set up GitHub Secrets for AWS access
   - Test deployment pipeline

---

## Troubleshooting

### Issue: Terraform init fails

**Solution**:
```powershell
# Clear Terraform cache
Remove-Item -Recurse -Force .terraform
Remove-Item .terraform.lock.hcl
terraform init
```

### Issue: Docker build fails

**Solution**:
- Ensure Docker Desktop is running
- Check disk space: `docker system df`
- Clean up if needed: `docker system prune -a`

### Issue: ECS tasks not starting

**Solution**:
```powershell
# Check task logs
aws logs tail /ecs/co-ownership-marketplace-dev --since 30m --region us-east-1

# Check task definition
aws ecs describe-task-definition --task-definition co-ownership-marketplace-dev-backend --region us-east-1
```

### Issue: Can't connect to database

**Solution**:
- Check security groups allow traffic
- Verify RDS is in "available" state
- Check connection string in Secrets Manager

### Issue: Terraform apply fails with "already exists"

**Solution**:
```powershell
# Import existing resource
terraform import aws_s3_bucket.terraform_state co-ownership-terraform-state
```

---

## Support Resources

- **Quick Start Guide**: `DEVOPS_QUICK_START_GUIDE.md`
- **Phase 1 Guide**: `DEVOPS_PHASE1_STARTED.md`
- **Complete Documentation**: `DEVOPS_IMPLEMENTATION_COMPLETE.md`
- **Terraform README**: `terraform/README.md`
- **Runbooks**: `runbooks/` directory
- **AWS Documentation**: https://docs.aws.amazon.com/

---

## Estimated Timeline

- Prerequisites: 15 minutes
- AWS Backend Setup: 10 minutes
- Docker Build & Push: 20 minutes
- Terraform Deployment: 45 minutes
- Verification: 10 minutes
- Database Migrations: 15 minutes
- Testing: 10 minutes
- Monitoring Setup: 10 minutes

**Total**: ~2-3 hours for complete dev environment deployment

---

**Ready to start? Begin with Step 1: Run Prerequisites Check**

```powershell
.\scripts\check-prerequisites.ps1
```
