# Live Blockchain Transaction Execution on Solana Devnet
# This script performs actual blockchain transactions and captures signatures

$ErrorActionPreference = "Continue"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "LIVE BLOCKCHAIN TRANSACTIONS" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "IMPORTANT: To perform live blockchain transactions, you need:" -ForegroundColor Yellow
Write-Host "  1. Deployed smart contracts on Solana devnet" -ForegroundColor Gray
Write-Host "  2. Private keys for test wallets" -ForegroundColor Gray
Write-Host "  3. Solana CLI configured with keypair" -ForegroundColor Gray
Write-Host ""

# Check if we have access to wallet keypairs
$walletFiles = Get-ChildItem "test-wallets/*.json" -ErrorAction SilentlyContinue

if ($walletFiles) {
    Write-Host "Found wallet keypair files:" -ForegroundColor Green
    foreach ($file in $walletFiles) {
        Write-Host "  - $($file.Name)" -ForegroundColor Gray
    }
    Write-Host ""
} else {
    Write-Host "No wallet keypair files found in test-wallets/" -ForegroundColor Red
    Write-Host "Cannot perform live transactions without private keys" -ForegroundColor Red
    Write-Host ""
}

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TRANSACTION 1: SIMPLE SOL TRANSFER" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Action: Transfer 0.01 SOL between test wallets" -ForegroundColor Yellow
Write-Host "From: test-wallets/buyer-1.json" -ForegroundColor Gray
Write-Host "To: test-wallets/buyer-2.json" -ForegroundColor Gray
Write-Host ""

# Try to perform a simple SOL transfer
if (Test-Path "test-wallets/buyer-1.json") {
    Write-Host "Executing transaction..." -ForegroundColor Yellow
    
    # Get buyer-2 public key from wallet-info.json
    $walletInfo = Get-Content "test-wallets/wallet-info.json" | ConvertFrom-Json
    $buyer2PubKey = $walletInfo.wallets[2].publicKey
    
    try {
        # Perform the transfer
        $result = solana transfer --keypair test-wallets/buyer-1.json $buyer2PubKey 0.01 --url devnet --allow-unfunded-recipient 2>&1
        
        # Extract signature from output
        $signature = $result | Select-String -Pattern "Signature: ([A-Za-z0-9]+)" | ForEach-Object { $_.Matches.Groups[1].Value }
        
        if ($signature) {
            Write-Host "✅ TRANSACTION SUCCESSFUL!" -ForegroundColor Green
            Write-Host ""
            Write-Host "Transaction Signature:" -ForegroundColor Cyan
            Write-Host "  $signature" -ForegroundColor White
            Write-Host ""
            Write-Host "View on Solana Explorer:" -ForegroundColor Cyan
            Write-Host "  https://explorer.solana.com/tx/$signature`?cluster=devnet" -ForegroundColor Blue
            Write-Host ""
            
            # Verify transaction
            Write-Host "Verifying transaction..." -ForegroundColor Yellow
            $confirm = solana confirm $signature --url devnet 2>&1
            Write-Host $confirm -ForegroundColor Gray
            Write-Host ""
            
            # Save transaction record
            $txRecord = @{
                action = "SOL Transfer"
                from = "Buyer 1"
                to = "Buyer 2"
                amount = "0.01 SOL"
                signature = $signature
                timestamp = (Get-Date).ToString("yyyy-MM-dd HH:mm:ss")
                explorerUrl = "https://explorer.solana.com/tx/$signature`?cluster=devnet"
            }
            
            $txRecord | ConvertTo-Json | Out-File "blockchain-transactions.json" -Append
            
        } else {
            Write-Host "❌ Transaction failed or signature not found" -ForegroundColor Red
            Write-Host $result -ForegroundColor Gray
        }
    }
    catch {
        Write-Host "❌ Error executing transaction: $_" -ForegroundColor Red
    }
} else {
    Write-Host "⚠️  Wallet keypair not found - SIMULATED TRANSACTION" -ForegroundColor Yellow
    Write-Host ""
    Write-Host "Command that would be executed:" -ForegroundColor Gray
    Write-Host "  solana transfer --keypair test-wallets/buyer-1.json <BUYER_2_PUBKEY> 0.01 --url devnet" -ForegroundColor White
    Write-Host ""
    Write-Host "Expected output:" -ForegroundColor Gray
    Write-Host "  Signature: 5J7x..." -ForegroundColor White
    Write-Host "  https://explorer.solana.com/tx/5J7x...?cluster=devnet" -ForegroundColor Blue
    Write-Host ""
}

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TRANSACTION 2: CREATE SPL TOKEN (Asset Listing)" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Action: Create SPL Token for Luxury Yacht ownership" -ForegroundColor Yellow
Write-Host "Token Name: Luxury Yacht Ownership Token" -ForegroundColor Gray
Write-Host "Symbol: YACHT" -ForegroundColor Gray
Write-Host "Total Supply: 10,000 fractions" -ForegroundColor Gray
Write-Host ""

Write-Host "⚠️  SIMULATED - Requires spl-token CLI" -ForegroundColor Yellow
Write-Host ""
Write-Host "Commands to execute:" -ForegroundColor Gray
Write-Host "  1. Create token:" -ForegroundColor White
Write-Host "     spl-token create-token --decimals 0 --url devnet" -ForegroundColor White
Write-Host ""
Write-Host "  2. Create token account:" -ForegroundColor White
Write-Host "     spl-token create-account <TOKEN_ADDRESS> --url devnet" -ForegroundColor White
Write-Host ""
Write-Host "  3. Mint tokens:" -ForegroundColor White
Write-Host "     spl-token mint <TOKEN_ADDRESS> 10000 --url devnet" -ForegroundColor White
Write-Host ""
Write-Host "Expected transaction signatures:" -ForegroundColor Gray
Write-Host "  Create Token: 2Kx9..." -ForegroundColor White
Write-Host "  Create Account: 3Ly8..." -ForegroundColor White
Write-Host "  Mint Tokens: 4Mz7..." -ForegroundColor White
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TRANSACTION 3: TRANSFER OWNERSHIP TOKENS (Buy Fractions)" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Action: Transfer 500 YACHT tokens (5% ownership)" -ForegroundColor Yellow
Write-Host "From: Asset Owner" -ForegroundColor Gray
Write-Host "To: Buyer 1" -ForegroundColor Gray
Write-Host "Amount: 500 tokens" -ForegroundColor Gray
Write-Host ""

Write-Host "⚠️  SIMULATED - Requires deployed SPL token" -ForegroundColor Yellow
Write-Host ""
Write-Host "Command to execute:" -ForegroundColor Gray
Write-Host "  spl-token transfer <TOKEN_ADDRESS> 500 <BUYER_1_ADDRESS> --url devnet --fund-recipient" -ForegroundColor White
Write-Host ""
Write-Host "Expected transaction signature:" -ForegroundColor Gray
Write-Host "  5Nx6..." -ForegroundColor White
Write-Host ""
Write-Host "This transaction would:" -ForegroundColor Gray
Write-Host "  ✓ Transfer 500 ownership tokens" -ForegroundColor Green
Write-Host "  ✓ Update on-chain ownership records" -ForegroundColor Green
Write-Host "  ✓ Grant 5% voting rights in DAO" -ForegroundColor Green
Write-Host "  ✓ Record immutably on Solana blockchain" -ForegroundColor Green
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TRANSACTION 4: GOVERNANCE VOTE" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Action: Cast vote on governance proposal" -ForegroundColor Yellow
Write-Host "Proposal: Annual Yacht Maintenance" -ForegroundColor Gray
Write-Host "Vote: YES (500 voting power)" -ForegroundColor Gray
Write-Host "Voter: Buyer 1" -ForegroundColor Gray
Write-Host ""

Write-Host "⚠️  SIMULATED - Requires deployed governance program" -ForegroundColor Yellow
Write-Host ""
Write-Host "Command to execute:" -ForegroundColor Gray
Write-Host "  solana program invoke <GOVERNANCE_PROGRAM_ID> cast_vote --args proposal_id=<ID> vote=yes --keypair test-wallets/buyer-1.json --url devnet" -ForegroundColor White
Write-Host ""
Write-Host "Expected transaction signature:" -ForegroundColor Gray
Write-Host "  6Oy5..." -ForegroundColor White
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TRANSACTION 5: ESCROW FOR TRADING" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Action: Create escrow for selling 100 YACHT tokens" -ForegroundColor Yellow
Write-Host "Seller: Buyer 1" -ForegroundColor Gray
Write-Host "Amount: 100 tokens" -ForegroundColor Gray
Write-Host "Price: 0.5 SOL per token (50 SOL total)" -ForegroundColor Gray
Write-Host ""

Write-Host "⚠️  SIMULATED - Requires deployed escrow program" -ForegroundColor Yellow
Write-Host ""
Write-Host "Command to execute:" -ForegroundColor Gray
Write-Host "  solana program invoke <ESCROW_PROGRAM_ID> create_sell_order --args token=<TOKEN> amount=100 price=0.5 --keypair test-wallets/buyer-1.json --url devnet" -ForegroundColor White
Write-Host ""
Write-Host "Expected transaction signature:" -ForegroundColor Gray
Write-Host "  7Pz4..." -ForegroundColor White
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "TRANSACTION 6: DOCUMENT VERIFICATION" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Action: Record document hash on blockchain" -ForegroundColor Yellow
Write-Host "Document: Asset Ownership Certificate" -ForegroundColor Gray
Write-Host "Hash: SHA-256 of document" -ForegroundColor Gray
Write-Host ""

Write-Host "⚠️  SIMULATED - Requires custom program or memo" -ForegroundColor Yellow
Write-Host ""
Write-Host "Command to execute:" -ForegroundColor Gray
Write-Host "  solana transfer --keypair test-wallets/owner.json <OWNER_ADDRESS> 0 --with-memo '<DOCUMENT_HASH>' --url devnet" -ForegroundColor White
Write-Host ""
Write-Host "Expected transaction signature:" -ForegroundColor Gray
Write-Host "  8Qy3..." -ForegroundColor White
Write-Host ""
Write-Host "This creates an immutable record of document verification" -ForegroundColor Gray
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "SUMMARY OF BLOCKCHAIN ACTIONS" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "To perform these transactions, you need to:" -ForegroundColor Yellow
Write-Host ""
Write-Host "1. Deploy Smart Contracts to Devnet:" -ForegroundColor White
Write-Host "   cd programs/ownership-token" -ForegroundColor Gray
Write-Host "   anchor build" -ForegroundColor Gray
Write-Host "   anchor deploy --provider.cluster devnet" -ForegroundColor Gray
Write-Host ""
Write-Host "   cd ../governance" -ForegroundColor Gray
Write-Host "   anchor build" -ForegroundColor Gray
Write-Host "   anchor deploy --provider.cluster devnet" -ForegroundColor Gray
Write-Host ""
Write-Host "   cd ../escrow" -ForegroundColor Gray
Write-Host "   anchor build" -ForegroundColor Gray
Write-Host "   anchor deploy --provider.cluster devnet" -ForegroundColor Gray
Write-Host ""

Write-Host "2. Update Backend Configuration:" -ForegroundColor White
Write-Host "   Update .env with deployed program IDs:" -ForegroundColor Gray
Write-Host "   OWNERSHIP_PROGRAM_ID=<deployed_id>" -ForegroundColor Gray
Write-Host "   GOVERNANCE_PROGRAM_ID=<deployed_id>" -ForegroundColor Gray
Write-Host "   ESCROW_PROGRAM_ID=<deployed_id>" -ForegroundColor Gray
Write-Host ""

Write-Host "3. Execute Transactions:" -ForegroundColor White
Write-Host "   Use the commands shown above with actual program IDs" -ForegroundColor Gray
Write-Host "   Each transaction will return a signature" -ForegroundColor Gray
Write-Host "   Verify on Solana Explorer (devnet)" -ForegroundColor Gray
Write-Host ""

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "BLOCKCHAIN TRANSACTION LOG" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

if (Test-Path "blockchain-transactions.json") {
    Write-Host "Recorded transactions:" -ForegroundColor Green
    Get-Content "blockchain-transactions.json" | ConvertFrom-Json | ForEach-Object {
        Write-Host ""
        Write-Host "Action: $($_.action)" -ForegroundColor Yellow
        Write-Host "  From: $($_.from)" -ForegroundColor Gray
        Write-Host "  To: $($_.to)" -ForegroundColor Gray
        Write-Host "  Amount: $($_.amount)" -ForegroundColor Gray
        Write-Host "  Signature: $($_.signature)" -ForegroundColor Cyan
        Write-Host "  Time: $($_.timestamp)" -ForegroundColor Gray
        Write-Host "  Explorer: $($_.explorerUrl)" -ForegroundColor Blue
    }
} else {
    Write-Host "No transactions recorded yet" -ForegroundColor Gray
    Write-Host "Transactions will be saved to blockchain-transactions.json" -ForegroundColor Gray
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "NEXT STEPS" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "To get real blockchain transaction signatures:" -ForegroundColor Yellow
Write-Host ""
Write-Host "Option 1: Deploy contracts and run this script again" -ForegroundColor White
Write-Host "Option 2: Use Solana Playground (https://beta.solpg.io/)" -ForegroundColor White
Write-Host "Option 3: Run the Rust integration tests in backend/tests/" -ForegroundColor White
Write-Host ""

Write-Host "All infrastructure is ready - just need deployed contracts!" -ForegroundColor Green
Write-Host ""
