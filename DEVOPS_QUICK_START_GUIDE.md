# DevOps Quick Start Guide

## Complete Step-by-Step Implementation

This guide will walk you through deploying your infrastructure to AWS in about 2-3 hours.

---

## Prerequisites (15 minutes)

### Step 1: Check What You Have

Run this command:

```powershell
.\scripts\check-prerequisites.ps1
```

### Step 2: Install Missing Tools

Based on the check results, install what's missing:

**If Terraform is missing:**
```powershell
choco install terraform
```

**If AWS CLI is missing:**
```powershell
choco install awscli
```

**If Docker is missing:**
```powershell
choco install docker-desktop
# Then start Docker Desktop from Start Menu
```

### Step 3: Configure AWS

If you don't have an AWS account:
1. Go to https://aws.amazon.com/
2. Click "Create an AWS Account"
3. Follow the signup process (requires credit card)

Once you have an account:
1. Log into AWS Console: https://console.aws.amazon.com/
2. Go to IAM → Users → Create User
3. Give it a name like "terraform-user"
4. Attach policy: "AdministratorAccess" (for initial setup)
5. Create access key → CLI
6. Save the Access Key ID and Secret Access Key

Now configure AWS CLI:

```powershell
aws configure
```

Enter:
- AWS Access Key ID: [paste your key]
- AWS Secret Access Key: [paste your secret]
- Default region: us-east-1
- Default output format: json

---

## AWS Backend Setup (10 minutes)

Run the automated setup script:

```powershell
.\scripts\setup-aws-backend.ps1
```

This creates:
- S3 bucket for Terraform state
- DynamoDB table for state locking
- ECR repository for Docker images

---

## Build and Push Docker Image (20 minutes)

### Step 1: Build the Image

```powershell
docker build -t co-ownership-marketplace:latest .
```

This will take 10-15 minutes the first time.

### Step 2: Push to ECR

```powershell
# Get your AWS account ID
$AWS_ACCOUNT_ID = (aws sts get-caller-identity --query Account --output text)

# Login to ECR
aws ecr get-login-password --region us-east-1 | docker login --username AWS --password-stdin "$AWS_ACCOUNT_ID.dkr.ecr.us-east-1.amazonaws.com"

# Tag the image
docker tag co-ownership-marketplace:latest "$AWS_ACCOUNT_ID.dkr.ecr.us-east-1.amazonaws.com/co-ownership-marketplace:latest"

# Push to ECR
docker push "$AWS_ACCOUNT_ID.dkr.ecr.us-east-1.amazonaws.com/co-ownership-marketplace:latest"
```

---

## Deploy Development Environment (45 minutes)

### Step 1: Create Terraform Variables

Create `terraform/environments/dev/terraform.tfvars`:

```hcl
project_name = "co-ownership-marketplace"

# Generate strong passwords (use a password generator)
db_master_password = "YourStrongPassword123!"
redis_auth_token = "YourStrongToken456!"
jwt_secret = "YourJWTSecret789!"

# Get Datadog API key from https://app.datadoghq.com/organization-settings/api-keys
# Or use a placeholder for now
datadog_api_key = "placeholder_get_from_datadog"

# Your Docker image (replace with your account ID)
container_image = "123456789012.dkr.ecr.us-east-1.amazonaws.com/co-ownership-marketplace:latest"

# Your email for alerts
alert_email = "your-email@example.com"
```

**Important**: Replace:
- `123456789012` with your actual AWS account ID
- Passwords with strong, unique values
- Email with your actual email

### Step 2: Initialize Terraform

```powershell
cd terraform/environments/dev
terraform init
```

### Step 3: Review the Plan

```powershell
terraform plan -out=tfplan
```

This shows you what will be created. Review it carefully.

### Step 4: Apply the Infrastructure

```powershell
terraform apply tfplan
```

This takes 30-40 minutes. Terraform will create:
- VPC with public/private subnets
- RDS PostgreSQL database
- ElastiCache Redis cluster
- Application Load Balancer
- ECS Fargate cluster
- Security groups
- Secrets Manager secrets

### Step 5: Get the Outputs

```powershell
terraform output
```

Save these values - you'll need them!

---

## Verify Deployment (10 minutes)

### Check ALB

```powershell
# Get ALB DNS name
$ALB_DNS = terraform output -raw alb_dns_name

# Test health endpoint
curl "http://$ALB_DNS/health"
```

You should see a 200 OK response.

### Check ECS Tasks

```powershell
aws ecs list-tasks `
  --cluster co-ownership-marketplace-dev-cluster `
  --region us-east-1
```

Should show running tasks.

### Check RDS

```powershell
aws rds describe-db-instances `
  --db-instance-identifier co-ownership-marketplace-dev-postgres `
  --region us-east-1 `
  --query 'DBInstances[0].DBInstanceStatus'
```

Should show "available".

---

## Run Database Migrations (15 minutes)

### Step 1: Connect to ECS Task

```powershell
# Get task ID
$TASK_ID = (aws ecs list-tasks `
  --cluster co-ownership-marketplace-dev-cluster `
  --service-name co-ownership-marketplace-dev-backend `
  --region us-east-1 `
  --query 'taskArns[0]' `
  --output text)

# Connect to task
aws ecs execute-command `
  --cluster co-ownership-marketplace-dev-cluster `
  --task $TASK_ID `
  --container backend `
  --interactive `
  --command "/bin/bash" `
  --region us-east-1
```

### Step 2: Run Migrations

Inside the container:

```bash
cd /app
./scripts/migrate.sh
exit
```

---

## Test the Application (10 minutes)

### Create a Test User

```powershell
$ALB_DNS = terraform output -raw alb_dns_name

# Register a user
curl -X POST "http://$ALB_DNS/api/v1/users/register" `
  -H "Content-Type: application/json" `
  -d '{
    "email": "test@example.com",
    "password": "TestPassword123!",
    "full_name": "Test User"
  }'
```

### List Assets

```powershell
curl "http://$ALB_DNS/api/v1/assets"
```

---

## Monitor Your Infrastructure

### CloudWatch Logs

```powershell
# View application logs
aws logs tail /ecs/co-ownership-marketplace-dev `
  --follow `
  --region us-east-1
```

### Check Alarms

```powershell
aws cloudwatch describe-alarms `
  --region us-east-1 `
  --query 'MetricAlarms[?starts_with(AlarmName, `co-ownership-marketplace-dev`)]'
```

---

## Cost Management

### Check Current Costs

```powershell
# Get cost estimate for last 7 days
aws ce get-cost-and-usage `
  --time-period Start=2026-03-01,End=2026-03-07 `
  --granularity DAILY `
  --metrics BlendedCost `
  --region us-east-1
```

### Set Up Billing Alerts

1. Go to AWS Console → Billing → Budgets
2. Create Budget
3. Set amount: $300/month for dev
4. Add email notification at 80% and 100%

---

## Troubleshooting

### Issue: Terraform Apply Fails

**Check AWS Limits:**
```powershell
aws service-quotas list-service-quotas `
  --service-code ec2 `
  --region us-east-1
```

**Check IAM Permissions:**
```powershell
aws iam get-user
```

### Issue: ECS Tasks Not Starting

**Check Task Logs:**
```powershell
aws logs tail /ecs/co-ownership-marketplace-dev `
  --since 10m `
  --region us-east-1
```

**Check Task Definition:**
```powershell
aws ecs describe-task-definition `
  --task-definition co-ownership-marketplace-dev-backend `
  --region us-east-1
```

### Issue: Can't Connect to Database

**Check Security Groups:**
```powershell
aws ec2 describe-security-groups `
  --filters "Name=tag:Name,Values=*co-ownership-marketplace-dev*" `
  --region us-east-1
```

**Check RDS Status:**
```powershell
aws rds describe-db-instances `
  --db-instance-identifier co-ownership-marketplace-dev-postgres `
  --region us-east-1
```

---

## Next Steps

### Deploy Staging Environment

```powershell
cd terraform/environments/staging
cp ../dev/terraform.tfvars terraform.tfvars
# Edit terraform.tfvars with staging values
terraform init
terraform plan -out=tfplan
terraform apply tfplan
```

### Deploy Production Environment

```powershell
cd terraform/environments/production
cp terraform.tfvars.example terraform.tfvars
# Edit terraform.tfvars with production values
terraform init
terraform plan -out=tfplan
# Review carefully!
terraform apply tfplan
```

### Set Up Monitoring

1. Sign up for Datadog: https://www.datadoghq.com/
2. Get API key
3. Update terraform.tfvars with real Datadog API key
4. Run `terraform apply` again

### Set Up CI/CD

Update `.github/workflows/deploy.yml` with your AWS credentials:

```yaml
env:
  AWS_REGION: us-east-1
  ECR_REPOSITORY: co-ownership-marketplace
  ECS_CLUSTER: co-ownership-marketplace-production-cluster
  ECS_SERVICE: co-ownership-marketplace-production-backend
```

---

## Cleanup (When Testing)

To destroy the dev environment and avoid charges:

```powershell
cd terraform/environments/dev
terraform destroy
```

**Warning**: This deletes everything! Make sure you have backups.

---

## Cost Summary

### Development Environment
- **Monthly**: ~$200
- **Daily**: ~$7
- **Hourly**: ~$0.30

### Staging Environment
- **Monthly**: ~$300
- **Daily**: ~$10
- **Hourly**: ~$0.42

### Production Environment
- **Monthly**: ~$650
- **Daily**: ~$22
- **Hourly**: ~$0.90

**Total for All Environments**: ~$1,150/month

---

## Support

If you encounter issues:

1. Check `DEVOPS_PHASE1_STARTED.md` for detailed troubleshooting
2. Review `terraform/README.md` for Terraform-specific help
3. Check AWS documentation: https://docs.aws.amazon.com/
4. Review runbooks in `runbooks/` directory

---

## Success Checklist

- [ ] Prerequisites installed and verified
- [ ] AWS account created and configured
- [ ] AWS backend (S3 + DynamoDB) created
- [ ] Docker image built and pushed to ECR
- [ ] Development environment deployed
- [ ] Database migrations run successfully
- [ ] Application accessible via ALB
- [ ] Health checks passing
- [ ] Monitoring configured
- [ ] Billing alerts set up

---

**You're now running on AWS! 🚀**

Next: Deploy staging and production environments following the same process.
