# Devnet Setup Script for Windows
# This script helps you set up the platform for devnet testing

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Devnet Setup for Co-Ownership Platform" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check if .env exists
if (!(Test-Path ".env")) {
    Write-Host "Creating .env file from .env.example..." -ForegroundColor Yellow
    Copy-Item ".env.example" ".env"
    Write-Host "✓ Created .env file" -ForegroundColor Green
} else {
    Write-Host "✓ .env file already exists" -ForegroundColor Green
}

Write-Host ""
Write-Host "Network Configuration:" -ForegroundColor Cyan
Write-Host "  Solana: Devnet (https://api.devnet.solana.com)" -ForegroundColor White
Write-Host "  Ethereum: Sepolia Testnet" -ForegroundColor White
Write-Host "  Bitcoin: Testnet3" -ForegroundColor White
Write-Host ""

Write-Host "Next Steps:" -ForegroundColor Cyan
Write-Host ""
Write-Host "1. Get Test Tokens:" -ForegroundColor Yellow
Write-Host "   Solana Devnet SOL: https://faucet.solana.com/" -ForegroundColor White
Write-Host "   Sepolia ETH: https://sepoliafaucet.com/" -ForegroundColor White
Write-Host "   Bitcoin Testnet: https://coinfaucet.eu/en/btc-testnet/" -ForegroundColor White
Write-Host ""

Write-Host "2. Update .env file with your API keys:" -ForegroundColor Yellow
Write-Host "   - ETHEREUM_RPC_URL (get from Alchemy or Infura)" -ForegroundColor White
Write-Host "   - Other API keys as needed" -ForegroundColor White
Write-Host ""

Write-Host "3. Generate Solana Devnet Keypair (optional):" -ForegroundColor Yellow
Write-Host "   solana-keygen new --outfile ./devnet-keypair.json" -ForegroundColor White
Write-Host "   solana config set --url devnet" -ForegroundColor White
Write-Host "   solana airdrop 2" -ForegroundColor White
Write-Host ""

Write-Host "4. Start the backend:" -ForegroundColor Yellow
Write-Host "   cd backend" -ForegroundColor White
Write-Host "   cargo run --release" -ForegroundColor White
Write-Host ""

Write-Host "5. Read the full guide:" -ForegroundColor Yellow
Write-Host "   See DEVNET_CONFIGURATION.md for detailed instructions" -ForegroundColor White
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Important Reminders:" -ForegroundColor Yellow
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "✓ All transactions use TEST networks only" -ForegroundColor Green
Write-Host "✓ No real funds are at risk" -ForegroundColor Green
Write-Host "✓ Test tokens are FREE from faucets" -ForegroundColor Green
Write-Host "✓ Devnet data may be reset periodically" -ForegroundColor Yellow
Write-Host "✗ Never use mainnet keys on devnet" -ForegroundColor Red
Write-Host "✗ Never use devnet keys on mainnet" -ForegroundColor Red
Write-Host ""

Write-Host "Setup complete! Ready for devnet testing." -ForegroundColor Green
Write-Host ""
