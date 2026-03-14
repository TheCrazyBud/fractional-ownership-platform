# AWS Terraform Backend Setup Script
# This script sets up the S3 bucket and DynamoDB table for Terraform state management

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "AWS Terraform Backend Setup" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Configuration
$BUCKET_NAME = "co-ownership-terraform-state"
$DYNAMODB_TABLE = "terraform-state-lock"
$AWS_REGION = "us-east-1"

# Check if AWS CLI is installed
Write-Host "Checking AWS CLI installation..." -ForegroundColor Yellow
try {
    $awsVersion = aws --version 2>&1
    Write-Host "✓ AWS CLI installed: $awsVersion" -ForegroundColor Green
} catch {
    Write-Host "✗ AWS CLI not found. Please install AWS CLI first." -ForegroundColor Red
    Write-Host "Download from: https://aws.amazon.com/cli/" -ForegroundColor Yellow
    exit 1
}

# Check AWS credentials
Write-Host "`nChecking AWS credentials..." -ForegroundColor Yellow
try {
    $identity = aws sts get-caller-identity 2>&1 | ConvertFrom-Json
    Write-Host "✓ AWS credentials configured" -ForegroundColor Green
    Write-Host "  Account: $($identity.Account)" -ForegroundColor Gray
    Write-Host "  User: $($identity.Arn)" -ForegroundColor Gray
} catch {
    Write-Host "✗ AWS credentials not configured" -ForegroundColor Red
    Write-Host "Run: aws configure" -ForegroundColor Yellow
    exit 1
}

# Create S3 bucket for Terraform state
Write-Host "`nCreating S3 bucket for Terraform state..." -ForegroundColor Yellow
try {
    # Check if bucket already exists
    $bucketExists = aws s3 ls "s3://$BUCKET_NAME" 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✓ S3 bucket already exists: $BUCKET_NAME" -ForegroundColor Green
    } else {
        # Create bucket
        aws s3 mb "s3://$BUCKET_NAME" --region $AWS_REGION
        if ($LASTEXITCODE -eq 0) {
            Write-Host "✓ S3 bucket created: $BUCKET_NAME" -ForegroundColor Green
        } else {
            throw "Failed to create S3 bucket"
        }
    }
} catch {
    Write-Host "✗ Error creating S3 bucket: $_" -ForegroundColor Red
    exit 1
}

# Enable versioning on S3 bucket
Write-Host "`nEnabling versioning on S3 bucket..." -ForegroundColor Yellow
try {
    aws s3api put-bucket-versioning `
        --bucket $BUCKET_NAME `
        --versioning-configuration Status=Enabled `
        --region $AWS_REGION
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✓ Versioning enabled on S3 bucket" -ForegroundColor Green
    } else {
        throw "Failed to enable versioning"
    }
} catch {
    Write-Host "✗ Error enabling versioning: $_" -ForegroundColor Red
    exit 1
}

# Enable encryption on S3 bucket
Write-Host "`nEnabling encryption on S3 bucket..." -ForegroundColor Yellow
try {
    aws s3api put-bucket-encryption `
        --bucket $BUCKET_NAME `
        --server-side-encryption-configuration '{
            "Rules": [{
                "ApplyServerSideEncryptionByDefault": {
                    "SSEAlgorithm": "AES256"
                }
            }]
        }' `
        --region $AWS_REGION
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✓ Encryption enabled on S3 bucket" -ForegroundColor Green
    } else {
        throw "Failed to enable encryption"
    }
} catch {
    Write-Host "✗ Error enabling encryption: $_" -ForegroundColor Red
    exit 1
}

# Block public access to S3 bucket
Write-Host "`nBlocking public access to S3 bucket..." -ForegroundColor Yellow
try {
    aws s3api put-public-access-block `
        --bucket $BUCKET_NAME `
        --public-access-block-configuration '{
            "BlockPublicAcls": true,
            "IgnorePublicAcls": true,
            "BlockPublicPolicy": true,
            "RestrictPublicBuckets": true
        }' `
        --region $AWS_REGION
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✓ Public access blocked on S3 bucket" -ForegroundColor Green
    } else {
        throw "Failed to block public access"
    }
} catch {
    Write-Host "✗ Error blocking public access: $_" -ForegroundColor Red
    exit 1
}

# Create DynamoDB table for state locking
Write-Host "`nCreating DynamoDB table for state locking..." -ForegroundColor Yellow
try {
    # Check if table already exists
    $tableExists = aws dynamodb describe-table --table-name $DYNAMODB_TABLE --region $AWS_REGION 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✓ DynamoDB table already exists: $DYNAMODB_TABLE" -ForegroundColor Green
    } else {
        # Create table
        aws dynamodb create-table `
            --table-name $DYNAMODB_TABLE `
            --attribute-definitions AttributeName=LockID,AttributeType=S `
            --key-schema AttributeName=LockID,KeyType=HASH `
            --billing-mode PAY_PER_REQUEST `
            --region $AWS_REGION
        
        if ($LASTEXITCODE -eq 0) {
            Write-Host "✓ DynamoDB table created: $DYNAMODB_TABLE" -ForegroundColor Green
            Write-Host "  Waiting for table to be active..." -ForegroundColor Gray
            aws dynamodb wait table-exists --table-name $DYNAMODB_TABLE --region $AWS_REGION
            Write-Host "✓ DynamoDB table is active" -ForegroundColor Green
        } else {
            throw "Failed to create DynamoDB table"
        }
    }
} catch {
    Write-Host "✗ Error creating DynamoDB table: $_" -ForegroundColor Red
    exit 1
}

# Create ECR repository
Write-Host "`nCreating ECR repository..." -ForegroundColor Yellow
try {
    $repoName = "co-ownership-marketplace"
    $repoExists = aws ecr describe-repositories --repository-names $repoName --region $AWS_REGION 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✓ ECR repository already exists: $repoName" -ForegroundColor Green
    } else {
        aws ecr create-repository `
            --repository-name $repoName `
            --image-scanning-configuration scanOnPush=true `
            --encryption-configuration encryptionType=AES256 `
            --region $AWS_REGION
        
        if ($LASTEXITCODE -eq 0) {
            Write-Host "✓ ECR repository created: $repoName" -ForegroundColor Green
        } else {
            throw "Failed to create ECR repository"
        }
    }
} catch {
    Write-Host "✗ Error creating ECR repository: $_" -ForegroundColor Red
    exit 1
}

# Summary
Write-Host "`n========================================" -ForegroundColor Cyan
Write-Host "Setup Complete!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Resources created:" -ForegroundColor Yellow
Write-Host "  ✓ S3 Bucket: $BUCKET_NAME" -ForegroundColor Green
Write-Host "    - Versioning: Enabled" -ForegroundColor Gray
Write-Host "    - Encryption: AES256" -ForegroundColor Gray
Write-Host "    - Public Access: Blocked" -ForegroundColor Gray
Write-Host "  ✓ DynamoDB Table: $DYNAMODB_TABLE" -ForegroundColor Green
Write-Host "    - Billing: Pay-per-request" -ForegroundColor Gray
Write-Host "  ✓ ECR Repository: co-ownership-marketplace" -ForegroundColor Green
Write-Host "    - Image Scanning: Enabled" -ForegroundColor Gray
Write-Host ""
Write-Host "Next steps:" -ForegroundColor Yellow
Write-Host "  1. Install Terraform: choco install terraform" -ForegroundColor White
Write-Host "  2. Initialize Terraform: cd terraform/environments/dev && terraform init" -ForegroundColor White
Write-Host "  3. Review the plan: terraform plan" -ForegroundColor White
Write-Host "  4. Apply infrastructure: terraform apply" -ForegroundColor White
Write-Host ""
