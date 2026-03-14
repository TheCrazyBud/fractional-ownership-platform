# Automated Development Environment Deployment Script
# This script automates the entire dev environment deployment process

param(
    [switch]$SkipPrerequisites,
    [switch]$SkipBackend,
    [switch]$SkipDocker,
    [switch]$SkipTerraform
)

$ErrorActionPreference = "Stop"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Development Environment Deployment" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Step 1: Prerequisites Check
if (-not $SkipPrerequisites) {
    Write-Host "Step 1: Checking Prerequisites..." -ForegroundColor Yellow
    .\scripts\check-prerequisites.ps1
    
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Prerequisites check failed. Please install missing tools." -ForegroundColor Red
        exit 1
    }
    Write-Host ""
}

# Step 2: AWS Backend Setup
if (-not $SkipBackend) {
    Write-Host "Step 2: Setting up AWS Backend..." -ForegroundColor Yellow
    .\scripts\setup-aws-backend.ps1
    
    if ($LASTEXITCODE -ne 0) {
        Write-Host "AWS backend setup failed." -ForegroundColor Red
        exit 1
    }
    Write-Host ""
}

# Step 3: Docker Build and Push
if (-not $SkipDocker) {
    Write-Host "Step 3: Building and Pushing Docker Image..." -ForegroundColor Yellow
    
    # Build image
    Write-Host "Building Docker image..." -ForegroundColor Gray
    docker build -t co-ownership-marketplace:latest .
    
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Docker build failed." -ForegroundColor Red
        exit 1
    }
    
    # Get AWS account ID
    $AWS_ACCOUNT_ID = (aws sts get-caller-identity --query Account --output text)
    Write-Host "AWS Account ID: $AWS_ACCOUNT_ID" -ForegroundColor Gray
    
    # Login to ECR
    Write-Host "Logging into ECR..." -ForegroundColor Gray
    aws ecr get-login-password --region us-east-1 | docker login --username AWS --password-stdin "$AWS_ACCOUNT_ID.dkr.ecr.us-east-1.amazonaws.com"
    
    if ($LASTEXITCODE -ne 0) {
        Write-Host "ECR login failed." -ForegroundColor Red
        exit 1
    }
    
    # Tag image
    Write-Host "Tagging image..." -ForegroundColor Gray
    docker tag co-ownership-marketplace:latest "$AWS_ACCOUNT_ID.dkr.ecr.us-east-1.amazonaws.com/co-ownership-marketplace:latest"
    
    # Push image
    Write-Host "Pushing image to ECR..." -ForegroundColor Gray
    docker push "$AWS_ACCOUNT_ID.dkr.ecr.us-east-1.amazonaws.com/co-ownership-marketplace:latest"
    
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Docker push failed." -ForegroundColor Red
        exit 1
    }
    
    Write-Host "✓ Docker image pushed successfully" -ForegroundColor Green
    Write-Host ""
}

# Step 4: Terraform Deployment
if (-not $SkipTerraform) {
    Write-Host "Step 4: Deploying Infrastructure with Terraform..." -ForegroundColor Yellow
    
    # Check if terraform.tfvars exists
    if (-not (Test-Path "terraform/environments/dev/terraform.tfvars")) {
        Write-Host "✗ terraform.tfvars not found!" -ForegroundColor Red
        Write-Host ""
        Write-Host "Please create terraform/environments/dev/terraform.tfvars" -ForegroundColor Yellow
        Write-Host "You can:" -ForegroundColor Yellow
        Write-Host "  1. Copy terraform.tfvars.example to terraform.tfvars" -ForegroundColor White
        Write-Host "  2. Run .\scripts\generate-secrets.ps1 to generate secure secrets" -ForegroundColor White
        Write-Host "  3. Fill in your AWS account ID and email" -ForegroundColor White
        exit 1
    }
    
    # Change to dev environment directory
    Push-Location terraform/environments/dev
    
    try {
        # Initialize Terraform
        Write-Host "Initializing Terraform..." -ForegroundColor Gray
        terraform init
        
        if ($LASTEXITCODE -ne 0) {
            throw "Terraform init failed"
        }
        
        # Plan
        Write-Host "Creating Terraform plan..." -ForegroundColor Gray
        terraform plan -out=tfplan
        
        if ($LASTEXITCODE -ne 0) {
            throw "Terraform plan failed"
        }
        
        # Ask for confirmation
        Write-Host ""
        Write-Host "========================================" -ForegroundColor Cyan
        Write-Host "Ready to apply infrastructure" -ForegroundColor Yellow
        Write-Host "========================================" -ForegroundColor Cyan
        Write-Host ""
        Write-Host "This will create ~40-50 AWS resources and take 30-40 minutes." -ForegroundColor Yellow
        Write-Host "Estimated cost: ~$200/month for dev environment" -ForegroundColor Yellow
        Write-Host ""
        $confirm = Read-Host "Continue with deployment? (yes/no)"
        
        if ($confirm -ne "yes") {
            Write-Host "Deployment cancelled." -ForegroundColor Yellow
            Pop-Location
            exit 0
        }
        
        # Apply
        Write-Host ""
        Write-Host "Applying Terraform plan..." -ForegroundColor Gray
        Write-Host "This will take 30-40 minutes..." -ForegroundColor Gray
        terraform apply tfplan
        
        if ($LASTEXITCODE -ne 0) {
            throw "Terraform apply failed"
        }
        
        Write-Host "✓ Infrastructure deployed successfully" -ForegroundColor Green
        Write-Host ""
        
        # Save outputs
        Write-Host "Saving Terraform outputs..." -ForegroundColor Gray
        terraform output > dev-outputs.txt
        
        # Display important outputs
        Write-Host ""
        Write-Host "========================================" -ForegroundColor Cyan
        Write-Host "Deployment Complete!" -ForegroundColor Green
        Write-Host "========================================" -ForegroundColor Cyan
        Write-Host ""
        Write-Host "Important outputs:" -ForegroundColor Yellow
        Write-Host ""
        
        $alb_dns = terraform output -raw alb_dns_name
        Write-Host "Application URL: http://$alb_dns" -ForegroundColor White
        Write-Host ""
        Write-Host "Full outputs saved to: dev-outputs.txt" -ForegroundColor Gray
        Write-Host ""
        
    } catch {
        Write-Host "✗ Deployment failed: $_" -ForegroundColor Red
        Pop-Location
        exit 1
    } finally {
        Pop-Location
    }
}

# Summary
Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Next Steps" -ForegroundColor Yellow
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "1. Verify deployment:" -ForegroundColor White
Write-Host "   cd terraform/environments/dev" -ForegroundColor Gray
Write-Host "   `$ALB_DNS = terraform output -raw alb_dns_name" -ForegroundColor Gray
Write-Host "   curl `"http://`$ALB_DNS/health`"" -ForegroundColor Gray
Write-Host ""
Write-Host "2. Run database migrations:" -ForegroundColor White
Write-Host "   See DEVOPS_EXECUTION_CHECKLIST.md Step 17-18" -ForegroundColor Gray
Write-Host ""
Write-Host "3. Test the application:" -ForegroundColor White
Write-Host "   See DEVOPS_EXECUTION_CHECKLIST.md Step 19-20" -ForegroundColor Gray
Write-Host ""
Write-Host "4. Set up monitoring:" -ForegroundColor White
Write-Host "   See DEVOPS_EXECUTION_CHECKLIST.md Step 21-22" -ForegroundColor Gray
Write-Host ""

Write-Host "Deployment script completed!" -ForegroundColor Green
