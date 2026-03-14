# Clear Next.js cache and restart frontend

Write-Host "Clearing Next.js cache..." -ForegroundColor Yellow

# Stop any running frontend processes
Write-Host "Stopping frontend processes..." -ForegroundColor Cyan
Get-Process -Name "node" -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "*frontend*" } | Stop-Process -Force

# Clear Next.js cache directories
$frontendDir = "frontend"

if (Test-Path "$frontendDir/.next") {
    Write-Host "Removing .next directory..." -ForegroundColor Cyan
    Remove-Item -Path "$frontendDir/.next" -Recurse -Force
}

if (Test-Path "$frontendDir/node_modules/.cache") {
    Write-Host "Removing node_modules cache..." -ForegroundColor Cyan
    Remove-Item -Path "$frontendDir/node_modules/.cache" -Recurse -Force
}

if (Test-Path "$frontendDir/.turbo") {
    Write-Host "Removing .turbo directory..." -ForegroundColor Cyan
    Remove-Item -Path "$frontendDir/.turbo" -Recurse -Force
}

Write-Host "`nCache cleared successfully!" -ForegroundColor Green
Write-Host "`nStarting frontend server..." -ForegroundColor Yellow

# Start frontend
Set-Location $frontendDir
npm run dev

Write-Host "`nFrontend started!" -ForegroundColor Green
