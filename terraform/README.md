# Terraform Infrastructure

This directory contains Infrastructure as Code (IaC) for the Co-Ownership Marketplace platform.

## Structure

```
terraform/
├── environments/          # Environment-specific configurations
│   ├── dev/              # Development environment
│   ├── staging/          # Staging environment
│   └── production/       # Production environment
├── modules/              # Reusable Terraform modules
│   ├── vpc/             # Network infrastructure
│   ├── ecs-fargate/     # Container orchestration
│   ├── rds/             # PostgreSQL database
│   ├── elasticache/     # Redis cache
│   ├── alb/             # Application Load Balancer
│   ├── waf/             # Web Application Firewall
│   ├── secrets/         # Secrets Manager
│   ├── monitoring/      # CloudWatch & Datadog
│   └── s3-backup/       # Backup storage
└── global/              # Global resources (Route53, ACM)
```

## Prerequisites

1. **Install Terraform**
   ```bash
   # Windows (using Chocolatey)
   choco install terraform
   
   # Or download from: https://www.terraform.io/downloads
   ```

2. **Configure AWS CLI**
   ```bash
   aws configure
   # Enter your AWS Access Key ID
   # Enter your AWS Secret Access Key
   # Default region: us-east-1
   # Default output format: json
   ```

3. **Set up Terraform Backend**
   ```bash
   # Create S3 bucket for state
   aws s3 mb s3://co-ownership-terraform-state --region us-east-1
   
   # Enable versioning
   aws s3api put-bucket-versioning \
     --bucket co-ownership-terraform-state \
     --versioning-configuration Status=Enabled
   
   # Create DynamoDB table for state locking
   aws dynamodb create-table \
     --table-name terraform-state-lock \
     --attribute-definitions AttributeName=LockID,AttributeType=S \
     --key-schema AttributeName=LockID,KeyType=HASH \
     --billing-mode PAY_PER_REQUEST \
     --region us-east-1
   ```

## Quick Start

### 1. Initialize Terraform

```bash
cd terraform/environments/dev
terraform init
```

### 2. Plan Infrastructure

```bash
terraform plan -out=tfplan
```

### 3. Apply Infrastructure

```bash
terraform apply tfplan
```

### 4. Destroy Infrastructure (when needed)

```bash
terraform destroy
```

## Environment Variables

Create a `terraform.tfvars` file in each environment:

```hcl
# terraform/environments/dev/terraform.tfvars
environment = "dev"
aws_region  = "us-east-1"

# VPC Configuration
vpc_cidr = "10.0.0.0/16"

# ECS Configuration
ecs_task_cpu    = "512"
ecs_task_memory = "1024"
ecs_desired_count = 1

# RDS Configuration
db_instance_class = "db.t3.micro"
db_allocated_storage = 20

# Redis Configuration
redis_node_type = "cache.t3.micro"

# Tags
tags = {
  Environment = "dev"
  Project     = "co-ownership-marketplace"
  ManagedBy   = "terraform"
}
```

## Deployment Workflow

### Development Environment

```bash
cd terraform/environments/dev
terraform init
terraform plan
terraform apply -auto-approve
```

### Staging Environment

```bash
cd terraform/environments/staging
terraform init
terraform plan
terraform apply  # Requires manual approval
```

### Production Environment

```bash
cd terraform/environments/production
terraform init
terraform plan -out=prod.tfplan
# Review plan carefully
terraform apply prod.tfplan
```

## State Management

- **Backend**: S3 bucket with versioning enabled
- **Locking**: DynamoDB table prevents concurrent modifications
- **Encryption**: State files encrypted at rest

## Security Best Practices

1. **Never commit** `terraform.tfvars` or `.tfstate` files
2. **Use** AWS Secrets Manager for sensitive data
3. **Enable** MFA for production deployments
4. **Review** all changes before applying
5. **Use** separate AWS accounts for each environment

## Troubleshooting

### State Lock Issues

```bash
# Force unlock (use with caution)
terraform force-unlock <LOCK_ID>
```

### State Drift

```bash
# Refresh state
terraform refresh

# Import existing resources
terraform import <resource_type>.<name> <resource_id>
```

### Module Updates

```bash
# Update modules
terraform get -update

# Reinitialize
terraform init -upgrade
```

## Cost Estimation

Use Terraform Cloud or Infracost for cost estimates:

```bash
# Install Infracost
curl -fsSL https://raw.githubusercontent.com/infracost/infracost/master/scripts/install.sh | sh

# Generate cost estimate
infracost breakdown --path .
```

## Support

For infrastructure issues:
- **Email**: devops@co-ownership-marketplace.com
- **Slack**: #infrastructure
- **Documentation**: https://docs.co-ownership-marketplace.com/infrastructure
