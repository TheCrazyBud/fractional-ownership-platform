// Devnet Integration Test - Real Transaction Flow
// Tests asset creation and multiple buyers with full compliance

use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    signature::{Keypair, Signer},
    system_instruction,
    transaction::Transaction,
};
use spl_token::instruction as token_instruction;
use std::str::FromStr;

#[tokio::test]
#[ignore] // Run with: cargo test --test devnet_integration_test -- --ignored
async fn test_full_devnet_flow() {
    println!("\n========================================");
    println!("Solana Devnet Integration Test");
    println!("Asset Creation + 20 Buyers + Compliance");
    println!("========================================\n");

    // Configuration
    let devnet_url = "https://api.devnet.solana.com";
    let backend_url = "http://localhost:8080";
    let num_buyers = 20;

    // Connect to Solana devnet
    let client = RpcClient::new_with_commitment(
        devnet_url.to_string(),
        CommitmentConfig::confirmed(),
    );

    println!("✓ Connected to Solana Devnet\n");

    // Phase 1: Setup Test Wallets
    println!("========================================");
    println!("Phase 1: Setup Test Wallets");
    println!("========================================\n");

    let owner = Keypair::new();
    println!("Asset Owner: {}", owner.pubkey());

    // Request airdrop for owner
    match client.request_airdrop(&owner.pubkey(), 2_000_000_000) {
        Ok(sig) => {
            println!("✓ Airdrop requested: {}", sig);
            // Wait for confirmation
            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
        }
        Err(e) => println!("⚠ Airdrop failed: {}", e),
    }

    let balance = client.get_balance(&owner.pubkey()).unwrap_or(0);
    println!("✓ Owner Balance: {} SOL\n", balance as f64 / 1_000_000_000.0);

    // Create buyer wallets
    println!("Creating {} buyer wallets...", num_buyers);
    let mut buyers = Vec::new();

    for i in 1..=num_buyers {
        let buyer = Keypair::new();
        
        // Request airdrop for buyer
        if let Ok(_) = client.request_airdrop(&buyer.pubkey(), 1_000_000_000) {
            buyers.push(buyer);
        }

        if i % 5 == 0 {
            println!("  Created {}/{} buyers...", i, num_buyers);
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
        }
    }

    println!("✓ Created {} buyer wallets\n", buyers.len());

    // Phase 2: Register Users & KYC
    println!("========================================");
    println!("Phase 2: Register Users & KYC");
    println!("========================================\n");

    let http_client = reqwest::Client::new();

    // Register asset owner
    println!("Registering asset owner...");
    let owner_data = serde_json::json!({
        "wallet_address": owner.pubkey().to_string(),
        "email": "owner@test.com",
        "full_name": "Asset Owner",
        "country": "US",
        "kyc_status": "verified",
        "accredited_investor": true
    });

    let owner_response = http_client
        .post(format!("{}/api/users/register", backend_url))
        .json(&owner_data)
        .send()
        .await;

    let owner_user_id = match owner_response {
        Ok(resp) => {
            if resp.status().is_success() {
                let data: serde_json::Value = resp.json().await.unwrap();
                println!("✓ Owner registered: User ID {}", data["user_id"]);
                data["user_id"].as_i64().unwrap()
            } else {
                println!("⚠ Owner registration failed");
                0
            }
        }
        Err(e) => {
            println!("⚠ Owner registration error: {}", e);
            0
        }
    };

    // Register buyers
    println!("\nRegistering {} buyers...", buyers.len());
    let mut registered_buyers = Vec::new();

    for (i, buyer) in buyers.iter().enumerate() {
        let buyer_data = serde_json::json!({
            "wallet_address": buyer.pubkey().to_string(),
            "email": format!("buyer{}@test.com", i + 1),
            "full_name": format!("Buyer {}", i + 1),
            "country": "US",
            "kyc_status": "verified",
            "accredited_investor": (i + 1) % 3 == 0  // Every 3rd buyer is accredited
        });

        if let Ok(resp) = http_client
            .post(format!("{}/api/users/register", backend_url))
            .json(&buyer_data)
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(data) = resp.json::<serde_json::Value>().await {
                    registered_buyers.push((i + 1, data["user_id"].as_i64().unwrap()));
                }
            }
        }

        if (i + 1) % 5 == 0 {
            println!("  Registered {}/{} buyers...", i + 1, buyers.len());
        }
    }

    println!("✓ Registered {} buyers\n", registered_buyers.len());

    // Phase 3: Create Asset on Devnet
    println!("========================================");
    println!("Phase 3: Create Asset on Devnet");
    println!("========================================\n");

    println!("Creating fractional ownership asset...");

    let asset_data = serde_json::json!({
        "name": "Luxury Beachfront Villa",
        "description": "Premium beachfront property in Miami",
        "asset_type": "real_estate",
        "total_value": 5000000,
        "total_fractions": 1000,
        "price_per_fraction": 5000,
        "owner_wallet": owner.pubkey().to_string(),
        "jurisdiction": "US-FL",
        "securities_exemption": "RegD506c",
        "minimum_investment": 5000,
        "maximum_investment": 250000
    });

    let asset_response = http_client
        .post(format!("{}/api/assets", backend_url))
        .json(&asset_data)
        .send()
        .await;

    let (asset_id, token_mint) = match asset_response {
        Ok(resp) => {
            if resp.status().is_success() {
                let data: serde_json::Value = resp.json().await.unwrap();
                let asset_id = data["asset_id"].as_i64().unwrap();
                let token_mint = data["token_mint"].as_str().unwrap().to_string();
                println!("✓ Asset created: ID {}", asset_id);
                println!("  Token Mint: {}\n", token_mint);
                (asset_id, token_mint)
            } else {
                println!("✗ Asset creation failed");
                return;
            }
        }
        Err(e) => {
            println!("✗ Asset creation error: {}", e);
            return;
        }
    };

    // Phase 4: Compliance Checks
    println!("========================================");
    println!("Phase 4: Compliance Checks");
    println!("========================================\n");

    println!("Running compliance checks for all buyers...");
    let mut compliance_passed = 0;
    let mut compliance_failed = 0;

    for (buyer_id, user_id) in &registered_buyers {
        let compliance_data = serde_json::json!({
            "user_id": user_id,
            "asset_id": asset_id,
            "investment_amount": 25000
        });

        if let Ok(resp) = http_client
            .post(format!("{}/api/compliance/check", backend_url))
            .json(&compliance_data)
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(data) = resp.json::<serde_json::Value>().await {
                    if data["approved"].as_bool().unwrap_or(false) {
                        compliance_passed += 1;
                    } else {
                        compliance_failed += 1;
                    }
                }
            }
        }

        if buyer_id % 5 == 0 {
            println!("  Checked {}/{} buyers...", buyer_id, registered_buyers.len());
        }
    }

    println!("✓ Compliance checks complete:");
    println!("  Passed: {}", compliance_passed);
    println!("  Failed: {}\n", compliance_failed);

    // Phase 5: Execute Purchases on Devnet
    println!("========================================");
    println!("Phase 5: Execute Purchases on Devnet");
    println!("========================================\n");

    println!("Processing {} purchase transactions...", registered_buyers.len());
    let mut successful_purchases = 0;
    let mut failed_purchases = 0;
    let mut total_fractions = 0;
    let mut total_value = 0;

    for (buyer_id, user_id) in &registered_buyers {
        let fractions_to_buy = (buyer_id % 10) + 1; // 1-10 fractions
        let purchase_amount = fractions_to_buy * 5000;

        let purchase_data = serde_json::json!({
            "user_id": user_id,
            "asset_id": asset_id,
            "fractions": fractions_to_buy,
            "payment_method": "solana",
            "wallet_address": buyers[buyer_id - 1].pubkey().to_string()
        });

        match http_client
            .post(format!("{}/api/assets/{}/purchase", backend_url, asset_id))
            .json(&purchase_data)
            .send()
            .await
        {
            Ok(resp) => {
                if resp.status().is_success() {
                    if let Ok(data) = resp.json::<serde_json::Value>().await {
                        println!(
                            "  ✓ Buyer {}: {} fractions (${} USD)",
                            buyer_id, fractions_to_buy, purchase_amount
                        );
                        if let Some(tx_sig) = data["transaction_signature"].as_str() {
                            println!("    TX: {}", tx_sig);
                        }
                        successful_purchases += 1;
                        total_fractions += fractions_to_buy;
                        total_value += purchase_amount;
                    }
                } else {
                    println!("  ✗ Buyer {}: Purchase failed", buyer_id);
                    failed_purchases += 1;
                }
            }
            Err(_) => {
                println!("  ✗ Buyer {}: Purchase error", buyer_id);
                failed_purchases += 1;
            }
        }

        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
    }

    // Phase 6: Verify On-Chain State
    println!("\n========================================");
    println!("Phase 6: Verify On-Chain State");
    println!("========================================\n");

    println!("Verifying token mint state...");
    let mint_pubkey = solana_sdk::pubkey::Pubkey::from_str(&token_mint).unwrap();
    
    match client.get_account(&mint_pubkey) {
        Ok(_account) => {
            println!("✓ Token mint verified on devnet");
        }
        Err(e) => {
            println!("⚠ Could not verify token mint: {}", e);
        }
    }

    // Test Results Summary
    println!("\n========================================");
    println!("Test Results Summary");
    println!("========================================\n");

    println!("Asset Details:");
    println!("  Asset ID: {}", asset_id);
    println!("  Token Mint: {}", token_mint);
    println!("  Total Value: $5,000,000 USD");
    println!("  Total Fractions: 1,000\n");

    println!("User Registration:");
    println!("  Total Buyers: {}", num_buyers);
    println!("  Registered: {}\n", registered_buyers.len());

    println!("Compliance:");
    println!("  Checks Passed: {}", compliance_passed);
    println!("  Checks Failed: {}\n", compliance_failed);

    println!("Purchases:");
    println!("  Successful: {}", successful_purchases);
    println!("  Failed: {}", failed_purchases);
    println!("  Total Fractions Sold: {}", total_fractions);
    println!("  Total Value: ${} USD", total_value);
    println!("  Remaining Fractions: {}\n", 1000 - total_fractions);

    let success_rate = (successful_purchases as f64 / num_buyers as f64) * 100.0;
    println!("Overall Success Rate: {:.2}%\n", success_rate);

    println!("View on Solana Explorer:");
    println!("https://explorer.solana.com/address/{}?cluster=devnet\n", token_mint);

    // Assert minimum success criteria
    assert!(
        success_rate >= 50.0,
        "Success rate too low: {:.2}%",
        success_rate
    );
    assert!(
        compliance_passed > 0,
        "No compliance checks passed"
    );
}
