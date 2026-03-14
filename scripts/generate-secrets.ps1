# Generate Secure Secrets Script
# This script generates strong random secrets for your Terraform variables

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Secure Secrets Generator" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

function Generate-SecurePassword {
    param(
        [int]$Length = 32
    )
    
    $chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*()-_=+[]{}|;:,.<>?"
    $password = -join ((1..$Length) | ForEach-Object { $chars[(Get-Random -Maximum $chars.Length)] })
    return $password
}

Write-Host "Generating secure secrets..." -ForegroundColor Yellow
Write-Host ""

# Generate secrets
$dbPassword = Generate-SecurePassword -Length 32
$redisToken = Generate-SecurePassword -Length 32
$jwtSecret = Generate-SecurePassword -Length 64

# Display secrets
Write-Host "Database Master Password:" -ForegroundColor Green
Write-Host $dbPassword -ForegroundColor White
Write-Host ""

Write-Host "Redis Auth Token:" -ForegroundColor Green
Write-Host $redisToken -ForegroundColor White
Write-Host ""

Write-Host "JWT Secret:" -ForegroundColor Green
Write-Host $jwtSecret -ForegroundColor White
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "IMPORTANT: Save these secrets securely!" -ForegroundColor Yellow
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "Copy these values to your terraform.tfvars file:" -ForegroundColor Yellow
Write-Host ""
Write-Host "db_master_password = `"$dbPassword`"" -ForegroundColor Gray
Write-Host "redis_auth_token = `"$redisToken`"" -ForegroundColor Gray
Write-Host "jwt_secret = `"$jwtSecret`"" -ForegroundColor Gray
Write-Host ""

# Optionally save to file
$saveToFile = Read-Host "Save to secrets.txt file? (y/n)"
if ($saveToFile -eq "y") {
    $secretsFile = "secrets-$(Get-Date -Format 'yyyyMMdd-HHmmss').txt"
    @"
# Generated Secrets - $(Get-Date)
# KEEP THIS FILE SECURE - DO NOT COMMIT TO GIT

db_master_password = "$dbPassword"
redis_auth_token = "$redisToken"
jwt_secret = "$jwtSecret"

# Next steps:
# 1. Copy these values to terraform/environments/dev/terraform.tfvars
# 2. Replace AWS account ID in container_image
# 3. Replace email address in alert_email
# 4. Delete this file after copying values
"@ | Out-File -FilePath $secretsFile -Encoding UTF8
    
    Write-Host "Secrets saved to: $secretsFile" -ForegroundColor Green
    Write-Host "Remember to delete this file after copying values!" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "Done!" -ForegroundColor Green
