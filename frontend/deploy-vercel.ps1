# Vercel Deployment Script for Windows PowerShell
# This script helps deploy the landing page to Vercel

Write-Host "🚀 Vercel Deployment Helper" -ForegroundColor Cyan
Write-Host "================================" -ForegroundColor Cyan
Write-Host ""

# Check if Vercel CLI is installed
$vercelInstalled = Get-Command vercel -ErrorAction SilentlyContinue

if (-not $vercelInstalled) {
    Write-Host "❌ Vercel CLI is not installed" -ForegroundColor Red
    Write-Host ""
    Write-Host "To install Vercel CLI, run:" -ForegroundColor Yellow
    Write-Host "  npm install -g vercel" -ForegroundColor White
    Write-Host ""
    Write-Host "Or deploy via Vercel Dashboard:" -ForegroundColor Yellow
    Write-Host "  https://vercel.com/dashboard" -ForegroundColor White
    Write-Host ""
    exit 1
}

Write-Host "✅ Vercel CLI is installed" -ForegroundColor Green
Write-Host ""

# Ask deployment type
Write-Host "Select deployment type:" -ForegroundColor Cyan
Write-Host "  1. Preview deployment (test)" -ForegroundColor White
Write-Host "  2. Production deployment" -ForegroundColor White
Write-Host ""

$choice = Read-Host "Enter choice (1 or 2)"

if ($choice -eq "1") {
    Write-Host ""
    Write-Host "🔨 Starting preview deployment..." -ForegroundColor Yellow
    Write-Host ""
    vercel
} elseif ($choice -eq "2") {
    Write-Host ""
    Write-Host "⚠️  This will deploy to PRODUCTION" -ForegroundColor Yellow
    Write-Host ""
    $confirm = Read-Host "Are you sure? (yes/no)"
    
    if ($confirm -eq "yes") {
        Write-Host ""
        Write-Host "🔨 Starting production deployment..." -ForegroundColor Yellow
        Write-Host ""
        vercel --prod
    } else {
        Write-Host ""
        Write-Host "❌ Deployment cancelled" -ForegroundColor Red
        exit 0
    }
} else {
    Write-Host ""
    Write-Host "❌ Invalid choice" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "✅ Deployment complete!" -ForegroundColor Green
Write-Host ""
Write-Host "Next steps:" -ForegroundColor Cyan
Write-Host "  1. Test your deployment URL" -ForegroundColor White
Write-Host "  2. Set environment variables if needed:" -ForegroundColor White
Write-Host "     vercel env add NEXT_PUBLIC_API_URL" -ForegroundColor Gray
Write-Host "  3. Configure custom domain (optional)" -ForegroundColor White
Write-Host ""
