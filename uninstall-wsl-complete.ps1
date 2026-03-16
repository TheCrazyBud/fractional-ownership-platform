# WSL Complete Uninstallation Script
# Run this script as Administrator

Write-Host "Starting WSL Complete Uninstallation..." -ForegroundColor Yellow
Write-Host ""

# Check if running as Administrator
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

if (-not $isAdmin) {
    Write-Host "ERROR: This script must be run as Administrator!" -ForegroundColor Red
    Write-Host "Right-click PowerShell and select 'Run as Administrator'" -ForegroundColor Red
    pause
    exit 1
}

Write-Host "Step 1: Disabling WSL feature..." -ForegroundColor Cyan
dism.exe /online /disable-feature /featurename:Microsoft-Windows-Subsystem-Linux /norestart

Write-Host ""
Write-Host "Step 2: Disabling Virtual Machine Platform..." -ForegroundColor Cyan
dism.exe /online /disable-feature /featurename:VirtualMachinePlatform /norestart

Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "WSL features have been disabled!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""
Write-Host "IMPORTANT: You must restart your computer for changes to take effect." -ForegroundColor Yellow
Write-Host ""
Write-Host "After restart, you can optionally delete these folders:" -ForegroundColor Cyan
Write-Host "  - $env:USERPROFILE\AppData\Local\Packages\CanonicalGroupLimited.*" -ForegroundColor White
Write-Host "  - $env:LOCALAPPDATA\Packages\Microsoft.WSL*" -ForegroundColor White
Write-Host ""

$restart = Read-Host "Would you like to restart now? (Y/N)"
if ($restart -eq "Y" -or $restart -eq "y") {
    Write-Host "Restarting computer in 10 seconds..." -ForegroundColor Yellow
    shutdown /r /t 10
} else {
    Write-Host "Please restart your computer manually when ready." -ForegroundColor Yellow
}
