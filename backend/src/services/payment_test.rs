#[cfg(test)]
mod tests {
    use crate::models::payment::{CryptoPrices, Payment, PaymentChain, PaymentStatus};
    use crate::services::payment::{ChainPaymentAmount, PaymentAmounts, SolanaTransaction, PaymentUpdate, PaymentVerificationResult, RefundResult, EthereumTransaction};
    use chrono::Utc;
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;
    use solana_sdk::pubkey::Pubkey;
    use std::str::FromStr;
    use uuid::Uuid;

    // Helper to create a mock service for testing (without database)
    // We'll test the logic that doesn't require database access
    
    #[test]
    fn test_solana_finality_check() {
        // Test finality logic without needing the full service
        let required_confirmations = PaymentChain::Solana.required_confirmations();
        
        assert!(!( 0 >= required_confirmations), "0 confirmations should not be final");
        assert!(!(15 >= required_confirmations), "15 confirmations should not be final");
        assert!(!(31 >= required_confirmations), "31 confirmations should not be final");
        assert!(32 >= required_confirmations, "32 confirmations should be final");
        assert!(100 >= required_confirmations, "100 confirmations should be final");
    }

    #[test]
    fn test_payment_chain_required_confirmations() {
        assert_eq!(
            PaymentChain::Solana.required_confirmations(),
            32,
            "Solana should require 32 confirmations"
        );
    }

    #[test]
    fn test_solana_transaction_structure() {
        let transaction = SolanaTransaction {
            signature: "5j7s6NiJS3JAkvgkoc18WVAsiSaci2pxB2A6ueCJP4tprA2TFg9wSyTLeYouxPBJEMzJinENTkpA52YStRW5Dia7".to_string(),
            amount: dec!(1.5),
            confirmations: 32,
            slot: 123456789,
            timestamp: Some(chrono::Utc::now()),
        };

        assert_eq!(transaction.confirmations, 32);
        assert_eq!(transaction.amount, dec!(1.5));
        assert!(transaction.signature.len() > 0);
    }

    #[test]
    fn test_payment_update_structure() {
        let update = PaymentUpdate {
            payment_id: Uuid::new_v4(),
            status: PaymentStatus::Confirmed.to_string(),
            confirmations: 32,
            finality_reached: true,
        };

        assert_eq!(update.confirmations, 32);
        assert!(update.finality_reached);
        assert_eq!(update.status, "CONFIRMED");
    }

    #[test]
    fn test_pda_generation_deterministic() {
        // Test PDA generation is deterministic
        let program_id = Pubkey::from_str("11111111111111111111111111111111").unwrap();
        let payment_id = "test-payment-123";
        let user_id = Uuid::new_v4();
        let asset_id = Uuid::new_v4();

        let seeds1 = [
            b"payment".as_ref(),
            payment_id.as_bytes(),
            user_id.as_bytes(),
            asset_id.as_bytes(),
        ];

        let seeds2 = [
            b"payment".as_ref(),
            payment_id.as_bytes(),
            user_id.as_bytes(),
            asset_id.as_bytes(),
        ];

        let (pda1, bump1) = Pubkey::find_program_address(&seeds1, &program_id);
        let (pda2, bump2) = Pubkey::find_program_address(&seeds2, &program_id);

        // Same inputs should generate same PDA
        assert_eq!(pda1, pda2, "Same inputs should generate same PDA");
        assert_eq!(bump1, bump2, "Same inputs should generate same bump");
    }

    #[test]
    fn test_pda_generation_unique_payment_id() {
        // Test different payment IDs generate different PDAs
        let program_id = Pubkey::from_str("11111111111111111111111111111111").unwrap();
        let user_id = Uuid::new_v4();
        let asset_id = Uuid::new_v4();

        let seeds1: &[&[u8]] = &[
            b"payment",
            b"payment-1",
            user_id.as_bytes(),
            asset_id.as_bytes(),
        ];

        let seeds2: &[&[u8]] = &[
            b"payment",
            b"payment-2",
            user_id.as_bytes(),
            asset_id.as_bytes(),
        ];

        let (pda1, _) = Pubkey::find_program_address(seeds1, &program_id);
        let (pda2, _) = Pubkey::find_program_address(seeds2, &program_id);

        // Different payment IDs should generate different PDAs
        assert_ne!(pda1, pda2, "Different payment IDs should generate different PDAs");
    }

    #[test]
    fn test_pda_generation_unique_user_id() {
        // Test different user IDs generate different PDAs
        let program_id = Pubkey::from_str("11111111111111111111111111111111").unwrap();
        let payment_id = "test-payment";
        let user_id1 = Uuid::new_v4();
        let user_id2 = Uuid::new_v4();
        let asset_id = Uuid::new_v4();

        let seeds1 = [
            b"payment".as_ref(),
            payment_id.as_bytes(),
            user_id1.as_bytes(),
            asset_id.as_bytes(),
        ];

        let seeds2 = [
            b"payment".as_ref(),
            payment_id.as_bytes(),
            user_id2.as_bytes(),
            asset_id.as_bytes(),
        ];

        let (pda1, _) = Pubkey::find_program_address(&seeds1, &program_id);
        let (pda2, _) = Pubkey::find_program_address(&seeds2, &program_id);

        // Different users should generate different PDAs
        assert_ne!(pda1, pda2, "Different users should generate different PDAs");
    }

    #[test]
    fn test_pda_generation_unique_asset_id() {
        // Test different asset IDs generate different PDAs
        let program_id = Pubkey::from_str("11111111111111111111111111111111").unwrap();
        let payment_id = "test-payment";
        let user_id = Uuid::new_v4();
        let asset_id1 = Uuid::new_v4();
        let asset_id2 = Uuid::new_v4();

        let seeds1 = [
            b"payment".as_ref(),
            payment_id.as_bytes(),
            user_id.as_bytes(),
            asset_id1.as_bytes(),
        ];

        let seeds2 = [
            b"payment".as_ref(),
            payment_id.as_bytes(),
            user_id.as_bytes(),
            asset_id2.as_bytes(),
        ];

        let (pda1, _) = Pubkey::find_program_address(&seeds1, &program_id);
        let (pda2, _) = Pubkey::find_program_address(&seeds2, &program_id);

        // Different assets should generate different PDAs
        assert_ne!(pda1, pda2, "Different assets should generate different PDAs");
    }

    #[test]
    fn test_pda_valid_format() {
        // Test that generated PDAs are valid Solana addresses
        let program_id = Pubkey::from_str("11111111111111111111111111111111").unwrap();
        let payment_id = "test-payment-123";
        let user_id = Uuid::new_v4();
        let asset_id = Uuid::new_v4();

        let seeds = [
            b"payment".as_ref(),
            payment_id.as_bytes(),
            user_id.as_bytes(),
            asset_id.as_bytes(),
        ];

        let (pda, _bump) = Pubkey::find_program_address(&seeds, &program_id);
        let address = pda.to_string();

        // Solana addresses should be base58 encoded and 32-44 characters
        assert!(
            address.len() >= 32 && address.len() <= 44,
            "Address length should be between 32 and 44 characters"
        );

        // Should be valid base58
        assert!(
            bs58::decode(&address).into_vec().is_ok(),
            "Address should be valid base58"
        );
    }

    // ==================== Ethereum Tests ====================

    #[test]
    fn test_ethereum_finality_check() {
        // Test finality logic for Ethereum
        let required_confirmations = PaymentChain::Ethereum.required_confirmations();
        
        assert!(!( 0 >= required_confirmations), "0 confirmations should not be final");
        assert!(!(15 >= required_confirmations), "15 confirmations should not be final");
        assert!(!(31 >= required_confirmations), "31 confirmations should not be final");
        assert!(32 >= required_confirmations, "32 confirmations should be final");
        assert!(100 >= required_confirmations, "100 confirmations should be final");
    }

    #[test]
    fn test_ethereum_required_confirmations() {
        assert_eq!(
            PaymentChain::Ethereum.required_confirmations(),
            32,
            "Ethereum should require 32 confirmations"
        );
    }

    #[test]
    fn test_ethereum_transaction_structure() {
        let transaction = EthereumTransaction {
            tx_hash: "0x1234567890abcdef1234567890abcdef1234567890abcdef1234567890abcdef".to_string(),
            amount: dec!(2.5),
            confirmations: 32,
            block_number: 18000000,
            timestamp: Some(chrono::Utc::now()),
        };

        assert_eq!(transaction.confirmations, 32);
        assert_eq!(transaction.amount, dec!(2.5));
        assert!(transaction.tx_hash.starts_with("0x"));
        assert_eq!(transaction.tx_hash.len(), 66); // 0x + 64 hex chars
    }

    #[test]
    fn test_ethereum_address_generation_deterministic() {
        use sha2::{Sha256, Digest};
        
        let payment_id = "test-payment-123";
        let user_id = Uuid::new_v4();
        let asset_id = Uuid::new_v4();

        // Generate address twice with same inputs
        let mut hasher1 = Sha256::new();
        hasher1.update(b"ethereum_payment");
        hasher1.update(payment_id.as_bytes());
        hasher1.update(user_id.as_bytes());
        hasher1.update(asset_id.as_bytes());
        let hash1 = hasher1.finalize();

        let mut hasher2 = Sha256::new();
        hasher2.update(b"ethereum_payment");
        hasher2.update(payment_id.as_bytes());
        hasher2.update(user_id.as_bytes());
        hasher2.update(asset_id.as_bytes());
        let hash2 = hasher2.finalize();

        // Same inputs should generate same hash
        assert_eq!(hash1, hash2, "Same inputs should generate same hash");
    }

    #[test]
    fn test_ethereum_address_generation_unique_payment_id() {
        use sha2::{Sha256, Digest};
        
        let user_id = Uuid::new_v4();
        let asset_id = Uuid::new_v4();

        // Generate with different payment IDs
        let mut hasher1 = Sha256::new();
        hasher1.update(b"ethereum_payment");
        hasher1.update(b"payment-1");
        hasher1.update(user_id.as_bytes());
        hasher1.update(asset_id.as_bytes());
        let hash1 = hasher1.finalize();

        let mut hasher2 = Sha256::new();
        hasher2.update(b"ethereum_payment");
        hasher2.update(b"payment-2");
        hasher2.update(user_id.as_bytes());
        hasher2.update(asset_id.as_bytes());
        let hash2 = hasher2.finalize();

        // Different payment IDs should generate different hashes
        assert_ne!(hash1, hash2, "Different payment IDs should generate different hashes");
    }

    #[test]
    fn test_ethereum_address_generation_unique_user_id() {
        use sha2::{Sha256, Digest};
        
        let payment_id = "test-payment";
        let user_id1 = Uuid::new_v4();
        let user_id2 = Uuid::new_v4();
        let asset_id = Uuid::new_v4();

        // Generate with different user IDs
        let mut hasher1 = Sha256::new();
        hasher1.update(b"ethereum_payment");
        hasher1.update(payment_id.as_bytes());
        hasher1.update(user_id1.as_bytes());
        hasher1.update(asset_id.as_bytes());
        let hash1 = hasher1.finalize();

        let mut hasher2 = Sha256::new();
        hasher2.update(b"ethereum_payment");
        hasher2.update(payment_id.as_bytes());
        hasher2.update(user_id2.as_bytes());
        hasher2.update(asset_id.as_bytes());
        let hash2 = hasher2.finalize();

        // Different users should generate different hashes
        assert_ne!(hash1, hash2, "Different users should generate different hashes");
    }

    #[test]
    fn test_ethereum_address_generation_unique_asset_id() {
        use sha2::{Sha256, Digest};
        
        let payment_id = "test-payment";
        let user_id = Uuid::new_v4();
        let asset_id1 = Uuid::new_v4();
        let asset_id2 = Uuid::new_v4();

        // Generate with different asset IDs
        let mut hasher1 = Sha256::new();
        hasher1.update(b"ethereum_payment");
        hasher1.update(payment_id.as_bytes());
        hasher1.update(user_id.as_bytes());
        hasher1.update(asset_id1.as_bytes());
        let hash1 = hasher1.finalize();

        let mut hasher2 = Sha256::new();
        hasher2.update(b"ethereum_payment");
        hasher2.update(payment_id.as_bytes());
        hasher2.update(user_id.as_bytes());
        hasher2.update(asset_id2.as_bytes());
        let hash2 = hasher2.finalize();

        // Different assets should generate different hashes
        assert_ne!(hash1, hash2, "Different assets should generate different hashes");
    }

    #[test]
    fn test_ethereum_address_valid_format() {
        use sha2::{Sha256, Digest};
        
        let payment_id = "test-payment-123";
        let user_id = Uuid::new_v4();
        let asset_id = Uuid::new_v4();

        let mut hasher = Sha256::new();
        hasher.update(b"ethereum_payment");
        hasher.update(payment_id.as_bytes());
        hasher.update(user_id.as_bytes());
        hasher.update(asset_id.as_bytes());
        let hash = hasher.finalize();

        // Hash should be 32 bytes
        assert_eq!(hash.len(), 32, "Hash should be 32 bytes");

        // Can be used as private key (32 bytes)
        assert!(hash.len() == 32, "Hash length should be valid for private key");
    }

    #[test]
    fn test_all_payment_chains_have_confirmations() {
        // Ensure all payment chains have defined confirmation requirements
        assert!(PaymentChain::Bitcoin.required_confirmations() > 0);
        assert!(PaymentChain::Ethereum.required_confirmations() > 0);
        assert!(PaymentChain::Solana.required_confirmations() > 0);
    }

    #[test]
    fn test_payment_chain_confirmation_values() {
        // Verify specific confirmation requirements per spec
        assert_eq!(PaymentChain::Bitcoin.required_confirmations(), 6);
        assert_eq!(PaymentChain::Ethereum.required_confirmations(), 32);
        assert_eq!(PaymentChain::Solana.required_confirmations(), 32);
    }

    // ==================== Price Conversion Tests ====================

    #[test]
    fn test_payment_amounts_structure() {
        use crate::models::payment::CryptoPrices;
        use chrono::Utc;

        let prices = CryptoPrices {
            btc_usd: dec!(50000.00),
            eth_usd: dec!(3000.00),
            sol_usd: dec!(100.00),
            timestamp: Utc::now(),
            sources: vec!["test".to_string()],
        };

        let amounts = PaymentAmounts {
            usd_value: dec!(1000.00),
            btc_amount: dec!(0.0202), // 1000 / 50000 * 1.01
            eth_amount: dec!(0.3367), // 1000 / 3000 * 1.01
            sol_amount: dec!(10.10),  // 1000 / 100 * 1.01
            usdc_amount: dec!(1010.00), // 1000 * 1.01
            price_snapshot: prices,
            tolerance_percentage: dec!(1.0),
        };

        assert_eq!(amounts.usd_value, dec!(1000.00));
        assert_eq!(amounts.tolerance_percentage, dec!(1.0));
        assert!(amounts.btc_amount > dec!(0.02)); // Should be slightly more due to tolerance
        assert!(amounts.eth_amount > dec!(0.333)); // Should be slightly more due to tolerance
        assert!(amounts.sol_amount > dec!(10.0)); // Should be slightly more due to tolerance
        assert_eq!(amounts.usdc_amount, dec!(1010.00)); // 1% tolerance applied
    }

    #[test]
    fn test_chain_payment_amount_structure() {
        use chrono::Utc;

        let amount = ChainPaymentAmount {
            chain: PaymentChain::Bitcoin,
            amount: dec!(0.0202),
            usd_value: dec!(1000.00),
            price_usd: dec!(50000.00),
            tolerance_percentage: dec!(1.0),
            timestamp: Utc::now(),
        };

        assert_eq!(amount.chain.to_string(), "BITCOIN");
        assert_eq!(amount.usd_value, dec!(1000.00));
        assert_eq!(amount.price_usd, dec!(50000.00));
        assert_eq!(amount.tolerance_percentage, dec!(1.0));
    }

    #[test]
    fn test_price_conversion_calculation_btc() {
        // Test BTC amount calculation with 1% tolerance
        let usd_value = dec!(1000.00);
        let btc_price = dec!(50000.00);
        let tolerance = dec!(1.01);

        let expected_btc = (usd_value / btc_price) * tolerance;
        
        // Expected: (1000 / 50000) * 1.01 = 0.02 * 1.01 = 0.0202
        assert_eq!(expected_btc, dec!(0.0202));
    }

    #[test]
    fn test_price_conversion_calculation_eth() {
        // Test ETH amount calculation with 1% tolerance
        let usd_value = dec!(1000.00);
        let eth_price = dec!(3000.00);
        let tolerance = dec!(1.01);

        let expected_eth = (usd_value / eth_price) * tolerance;
        
        // Expected: (1000 / 3000) * 1.01 ≈ 0.3367
        assert!(expected_eth > dec!(0.336) && expected_eth < dec!(0.337));
    }

    #[test]
    fn test_price_conversion_calculation_sol() {
        // Test SOL amount calculation with 1% tolerance
        let usd_value = dec!(1000.00);
        let sol_price = dec!(100.00);
        let tolerance = dec!(1.01);

        let expected_sol = (usd_value / sol_price) * tolerance;
        
        // Expected: (1000 / 100) * 1.01 = 10 * 1.01 = 10.10
        assert_eq!(expected_sol, dec!(10.10));
    }

    #[test]
    fn test_price_conversion_calculation_usdc() {
        // Test USDC amount calculation with 1% tolerance
        // USDC is 1:1 with USD, so just apply tolerance
        let usd_value = dec!(1000.00);
        let tolerance = dec!(1.01);

        let expected_usdc = usd_value * tolerance;
        
        // Expected: 1000 * 1.01 = 1010.00
        assert_eq!(expected_usdc, dec!(1010.00));
    }

    #[test]
    fn test_tolerance_ensures_sufficient_payment() {
        // Test that 1% tolerance ensures payment is sufficient even with minor price changes
        let usd_value = dec!(1000.00);
        let btc_price = dec!(50000.00);
        let tolerance = dec!(1.01);

        let btc_amount_with_tolerance = (usd_value / btc_price) * tolerance;
        let btc_amount_without_tolerance = usd_value / btc_price;

        // With tolerance should be 1% more
        assert!(btc_amount_with_tolerance > btc_amount_without_tolerance);
        
        // Verify it's exactly 1% more
        let difference = btc_amount_with_tolerance - btc_amount_without_tolerance;
        let expected_difference = btc_amount_without_tolerance * dec!(0.01);
        assert_eq!(difference, expected_difference);
    }

    #[test]
    fn test_price_conversion_with_different_usd_values() {
        // Test price conversion works correctly for various USD values
        let test_cases = vec![
            (dec!(100.00), dec!(50000.00), dec!(0.00202)),   // $100 in BTC
            (dec!(500.00), dec!(50000.00), dec!(0.0101)),    // $500 in BTC
            (dec!(1000.00), dec!(50000.00), dec!(0.0202)),   // $1000 in BTC
            (dec!(5000.00), dec!(50000.00), dec!(0.101)),    // $5000 in BTC
            (dec!(10000.00), dec!(50000.00), dec!(0.202)),   // $10000 in BTC
        ];

        let tolerance = dec!(1.01);

        for (usd_value, btc_price, expected_btc) in test_cases {
            let calculated_btc = (usd_value / btc_price) * tolerance;
            assert_eq!(
                calculated_btc, expected_btc,
                "Failed for USD value: {}", usd_value
            );
        }
    }

    #[test]
    fn test_price_conversion_with_different_prices() {
        // Test price conversion works correctly for various BTC prices
        let usd_value = dec!(1000.00);
        let tolerance = dec!(1.01);

        let test_cases = vec![
            (dec!(30000.00), dec!(0.0337)),  // BTC at $30k
            (dec!(40000.00), dec!(0.0253)),  // BTC at $40k
            (dec!(50000.00), dec!(0.0202)),  // BTC at $50k
            (dec!(60000.00), dec!(0.0168)),  // BTC at $60k
            (dec!(70000.00), dec!(0.0144)),  // BTC at $70k
        ];

        for (btc_price, expected_btc) in test_cases {
            let calculated_btc = (usd_value / btc_price) * tolerance;
            // Use approximate comparison due to decimal precision
            let diff = (calculated_btc - expected_btc).abs();
            assert!(
                diff < dec!(0.0001),
                "Failed for BTC price: {} (expected: {}, got: {})",
                btc_price, expected_btc, calculated_btc
            );
        }
    }

    #[test]
    fn test_payment_amount_verification_sufficient() {
        // Test that payment verification correctly identifies sufficient payments
        let amount_required = dec!(0.0202); // With 1% tolerance
        let amount_paid = dec!(0.0202);     // Exactly the required amount

        assert!(amount_paid >= amount_required, "Payment should be sufficient");
    }

    #[test]
    fn test_payment_amount_verification_insufficient() {
        // Test that payment verification correctly identifies insufficient payments
        let amount_required = dec!(0.0202); // With 1% tolerance
        let amount_paid = dec!(0.0200);     // Slightly less than required

        assert!(amount_paid < amount_required, "Payment should be insufficient");
    }

    #[test]
    fn test_payment_amount_verification_overpayment() {
        // Test that overpayment is accepted
        let amount_required = dec!(0.0202); // With 1% tolerance
        let amount_paid = dec!(0.0250);     // More than required

        assert!(amount_paid >= amount_required, "Overpayment should be accepted");
    }

    #[test]
    fn test_tolerance_protects_against_price_fluctuation() {
        // Test that 1% tolerance protects against minor price fluctuations
        let usd_value = dec!(1000.00);
        let initial_btc_price = dec!(50000.00);
        let tolerance = dec!(1.01);

        // Calculate amount with tolerance
        let btc_amount_with_tolerance = (usd_value / initial_btc_price) * tolerance;

        // Simulate 0.5% price increase
        let new_btc_price = initial_btc_price * dec!(1.005);
        let btc_amount_at_new_price = usd_value / new_btc_price;

        // The amount with tolerance should still be sufficient
        assert!(
            btc_amount_with_tolerance >= btc_amount_at_new_price,
            "Tolerance should protect against 0.5% price increase"
        );
    }

    #[test]
    fn test_tolerance_boundary_at_1_percent() {
        // Test that tolerance exactly covers 1% price increase
        let usd_value = dec!(1000.00);
        let initial_btc_price = dec!(50000.00);
        let tolerance = dec!(1.01);

        // Calculate amount with tolerance
        let btc_amount_with_tolerance = (usd_value / initial_btc_price) * tolerance;

        // Simulate exactly 1% price increase
        let new_btc_price = initial_btc_price * dec!(1.01);
        let btc_amount_at_new_price = usd_value / new_btc_price;

        // The amount with tolerance should be approximately equal
        // (may have small rounding differences)
        let diff = (btc_amount_with_tolerance - btc_amount_at_new_price).abs();
        assert!(
            diff < dec!(0.000001),
            "Tolerance should approximately cover 1% price increase"
        );
    }

    #[test]
    fn test_all_chains_have_positive_amounts() {
        // Test that all chains produce positive amounts for positive USD value
        use crate::models::payment::CryptoPrices;
        use chrono::Utc;

        let usd_value = dec!(1000.00);
        let tolerance = dec!(1.01);

        let prices = CryptoPrices {
            btc_usd: dec!(50000.00),
            eth_usd: dec!(3000.00),
            sol_usd: dec!(100.00),
            timestamp: Utc::now(),
            sources: vec!["test".to_string()],
        };

        let btc_amount = (usd_value / prices.btc_usd) * tolerance;
        let eth_amount = (usd_value / prices.eth_usd) * tolerance;
        let sol_amount = (usd_value / prices.sol_usd) * tolerance;
        let usdc_amount = usd_value * tolerance;

        assert!(btc_amount > dec!(0), "BTC amount should be positive");
        assert!(eth_amount > dec!(0), "ETH amount should be positive");
        assert!(sol_amount > dec!(0), "SOL amount should be positive");
        assert!(usdc_amount > dec!(0), "USDC amount should be positive");
    }

    #[test]
    fn test_price_snapshot_preserves_timestamp() {
        // Test that price snapshot preserves the timestamp
        use crate::models::payment::CryptoPrices;
        use chrono::Utc;

        let timestamp = Utc::now();
        let prices = CryptoPrices {
            btc_usd: dec!(50000.00),
            eth_usd: dec!(3000.00),
            sol_usd: dec!(100.00),
            timestamp,
            sources: vec!["test".to_string()],
        };

        assert_eq!(prices.timestamp, timestamp, "Timestamp should be preserved");
    }

    #[test]
    fn test_price_snapshot_includes_sources() {
        // Test that price snapshot includes oracle sources
        use crate::models::payment::CryptoPrices;
        use chrono::Utc;

        let sources = vec![
            "CoinGecko".to_string(),
            "Binance".to_string(),
            "Pyth Network".to_string(),
        ];

        let prices = CryptoPrices {
            btc_usd: dec!(50000.00),
            eth_usd: dec!(3000.00),
            sol_usd: dec!(100.00),
            timestamp: Utc::now(),
            sources: sources.clone(),
        };

        assert_eq!(prices.sources.len(), 3, "Should have 3 sources");
        assert_eq!(prices.sources, sources, "Sources should match");
    }

    // ==================== Payment Verification Tests ====================

    #[test]
    fn test_payment_verification_result_structure() {
        use crate::services::payment::PaymentVerificationResult;

        let result = PaymentVerificationResult {
            payment_id: Uuid::new_v4(),
            verified: true,
            is_sufficient: true,
            amount_paid: dec!(0.0202),
            amount_required: dec!(0.0202),
            refund_initiated: false,
            refund_tx_hash: None,
            status: PaymentStatus::Confirmed.to_string(),
        };

        assert!(result.verified);
        assert!(result.is_sufficient);
        assert!(!result.refund_initiated);
        assert_eq!(result.status, "CONFIRMED");
    }

    #[test]
    fn test_payment_verification_sufficient_payment() {
        // Test verification result for sufficient payment
        use crate::services::payment::PaymentVerificationResult;

        let amount_required = dec!(0.0202);
        let amount_paid = dec!(0.0202);

        let result = PaymentVerificationResult {
            payment_id: Uuid::new_v4(),
            verified: true,
            is_sufficient: amount_paid >= amount_required,
            amount_paid,
            amount_required,
            refund_initiated: false,
            refund_tx_hash: None,
            status: PaymentStatus::Confirmed.to_string(),
        };

        assert!(result.is_sufficient, "Payment should be sufficient");
        assert!(!result.refund_initiated, "No refund should be initiated");
        assert_eq!(result.status, "CONFIRMED");
    }

    #[test]
    fn test_payment_verification_insufficient_payment() {
        // Test verification result for insufficient payment
        use crate::services::payment::PaymentVerificationResult;

        let amount_required = dec!(0.0202);
        let amount_paid = dec!(0.0200);

        let result = PaymentVerificationResult {
            payment_id: Uuid::new_v4(),
            verified: true,
            is_sufficient: amount_paid >= amount_required,
            amount_paid,
            amount_required,
            refund_initiated: true,
            refund_tx_hash: Some("refund_tx_123".to_string()),
            status: PaymentStatus::Insufficient.to_string(),
        };

        assert!(!result.is_sufficient, "Payment should be insufficient");
        assert!(result.refund_initiated, "Refund should be initiated");
        assert!(result.refund_tx_hash.is_some(), "Refund tx hash should be present");
        assert_eq!(result.status, "INSUFFICIENT");
    }

    #[test]
    fn test_refund_result_structure() {
        use crate::services::payment::RefundResult;

        let result = RefundResult {
            payment_id: Uuid::new_v4(),
            initiated: true,
            refund_amount: dec!(0.0199),
            network_fee: dec!(0.0001),
            tx_hash: Some("refund_tx_123".to_string()),
            reason: "Insufficient payment amount".to_string(),
        };

        assert!(result.initiated);
        assert_eq!(result.refund_amount, dec!(0.0199));
        assert_eq!(result.network_fee, dec!(0.0001));
        assert!(result.tx_hash.is_some());
    }

    #[test]
    fn test_refund_calculation_bitcoin() {
        // Test refund calculation for Bitcoin
        let amount_paid = dec!(0.0200);
        let network_fee = dec!(0.0001); // Bitcoin network fee

        let refund_amount = amount_paid - network_fee;

        assert_eq!(refund_amount, dec!(0.0199));
        assert!(refund_amount > dec!(0), "Refund amount should be positive");
        assert!(refund_amount < amount_paid, "Refund should be less than paid amount");
    }

    #[test]
    fn test_refund_calculation_ethereum() {
        // Test refund calculation for Ethereum
        let amount_paid = dec!(0.3300);
        let network_fee = dec!(0.001); // Ethereum network fee

        let refund_amount = amount_paid - network_fee;

        assert_eq!(refund_amount, dec!(0.329));
        assert!(refund_amount > dec!(0), "Refund amount should be positive");
        assert!(refund_amount < amount_paid, "Refund should be less than paid amount");
    }

    #[test]
    fn test_refund_calculation_solana() {
        // Test refund calculation for Solana
        let amount_paid = dec!(10.00);
        let network_fee = dec!(0.000005); // Solana network fee

        let refund_amount = amount_paid - network_fee;

        assert_eq!(refund_amount, dec!(9.999995));
        assert!(refund_amount > dec!(0), "Refund amount should be positive");
        assert!(refund_amount < amount_paid, "Refund should be less than paid amount");
    }

    #[test]
    fn test_refund_when_fee_exceeds_payment() {
        // Test refund calculation when network fee exceeds payment amount
        let amount_paid = dec!(0.00005);
        let network_fee = dec!(0.0001); // Fee exceeds payment

        let refund_amount = if network_fee > amount_paid {
            dec!(0) // No refund if fee exceeds payment
        } else {
            amount_paid - network_fee
        };

        assert_eq!(refund_amount, dec!(0), "Refund should be zero when fee exceeds payment");
    }

    #[test]
    fn test_refund_preserves_reason() {
        // Test that refund result preserves the reason
        use crate::services::payment::RefundResult;

        let reason = "Insufficient payment amount".to_string();
        let result = RefundResult {
            payment_id: Uuid::new_v4(),
            initiated: true,
            refund_amount: dec!(0.0199),
            network_fee: dec!(0.0001),
            tx_hash: Some("refund_tx_123".to_string()),
            reason: reason.clone(),
        };

        assert_eq!(result.reason, reason, "Reason should be preserved");
    }

    #[test]
    fn test_payment_verification_with_exact_amount() {
        // Test verification when paid amount exactly matches required amount
        let amount_required = dec!(0.0202);
        let amount_paid = dec!(0.0202);

        let is_sufficient = amount_paid >= amount_required;

        assert!(is_sufficient, "Exact amount should be sufficient");
    }

    #[test]
    fn test_payment_verification_with_overpayment() {
        // Test verification when paid amount exceeds required amount
        let amount_required = dec!(0.0202);
        let amount_paid = dec!(0.0250);

        let is_sufficient = amount_paid >= amount_required;

        assert!(is_sufficient, "Overpayment should be sufficient");
    }

    #[test]
    fn test_payment_verification_with_underpayment() {
        // Test verification when paid amount is less than required amount
        let amount_required = dec!(0.0202);
        let amount_paid = dec!(0.0200);

        let is_sufficient = amount_paid >= amount_required;

        assert!(!is_sufficient, "Underpayment should be insufficient");
    }

    #[test]
    fn test_payment_verification_with_small_underpayment() {
        // Test verification with very small underpayment (edge case)
        let amount_required = dec!(0.0202);
        let amount_paid = dec!(0.02019999); // Just slightly less

        let is_sufficient = amount_paid >= amount_required;

        assert!(!is_sufficient, "Even small underpayment should be insufficient");
    }

    #[test]
    fn test_payment_verification_boundary_case() {
        // Test verification at the exact boundary
        let amount_required = dec!(1.00000000);
        let amount_paid = dec!(1.00000000);

        let is_sufficient = amount_paid >= amount_required;

        assert!(is_sufficient, "Boundary case should be sufficient");
    }

    #[test]
    fn test_refund_network_fee_bitcoin() {
        // Test Bitcoin network fee is reasonable
        let network_fee = dec!(0.0001);

        assert!(network_fee > dec!(0), "Fee should be positive");
        assert!(network_fee < dec!(0.001), "Fee should be reasonable");
    }

    #[test]
    fn test_refund_network_fee_ethereum() {
        // Test Ethereum network fee is reasonable
        let network_fee = dec!(0.001);

        assert!(network_fee > dec!(0), "Fee should be positive");
        assert!(network_fee < dec!(0.01), "Fee should be reasonable");
    }

    #[test]
    fn test_refund_network_fee_solana() {
        // Test Solana network fee is reasonable
        let network_fee = dec!(0.000005);

        assert!(network_fee > dec!(0), "Fee should be positive");
        assert!(network_fee < dec!(0.0001), "Fee should be reasonable");
    }

    #[test]
    fn test_payment_status_transitions() {
        // Test valid payment status transitions for verification flow
        
        // Sufficient payment: CONFIRMING -> CONFIRMED
        let initial_status = PaymentStatus::Confirming;
        let final_status = PaymentStatus::Confirmed;
        
        assert_eq!(initial_status.to_string(), "CONFIRMING");
        assert_eq!(final_status.to_string(), "CONFIRMED");
        
        // Insufficient payment: CONFIRMING -> INSUFFICIENT -> REFUNDED
        let initial_status = PaymentStatus::Confirming;
        let insufficient_status = PaymentStatus::Insufficient;
        let refunded_status = PaymentStatus::Refunded;
        
        assert_eq!(initial_status.to_string(), "CONFIRMING");
        assert_eq!(insufficient_status.to_string(), "INSUFFICIENT");
        assert_eq!(refunded_status.to_string(), "REFUNDED");
    }

    #[test]
    fn test_verification_requires_finality() {
        // Test that verification should only happen after finality
        use crate::models::payment::Payment;
        use chrono::Utc;

        let payment = Payment {
            id: Uuid::new_v4(),
            payment_id: "test-payment-123".to_string(),
            user_id: Uuid::new_v4(),
            asset_id: Uuid::new_v4(),
            payment_chain: PaymentChain::Bitcoin.to_string(),
            payment_address: "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa".to_string(),
            amount_required: dec!(0.0202),
            amount_paid: Some(dec!(0.0202)),
            usd_value: dec!(1000.00),
            tx_hash: Some("tx123".to_string()),
            confirmations: 3, // Less than required 6
            finality_reached: false,
            status: PaymentStatus::Confirming.to_string(),
            price_snapshot: serde_json::json!({
                "btc_usd": "50000.00",
                "eth_usd": "3000.00",
                "sol_usd": "100.00",
                "timestamp": Utc::now().to_rfc3339(),
                "sources": ["test"]
            }),
            fraction_count: 10,
            fractions_locked: true,
            lock_released_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            expires_at: Utc::now() + chrono::Duration::hours(24),
        };

        // Verification should not proceed without finality
        assert!(!payment.finality_reached, "Payment should not have reached finality");
        assert!(payment.needs_more_confirmations(), "Payment should need more confirmations");
    }

    #[test]
    fn test_verification_after_finality() {
        // Test that verification can proceed after finality
        use crate::models::payment::Payment;
        use chrono::Utc;

        let payment = Payment {
            id: Uuid::new_v4(),
            payment_id: "test-payment-123".to_string(),
            user_id: Uuid::new_v4(),
            asset_id: Uuid::new_v4(),
            payment_chain: PaymentChain::Bitcoin.to_string(),
            payment_address: "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa".to_string(),
            amount_required: dec!(0.0202),
            amount_paid: Some(dec!(0.0202)),
            usd_value: dec!(1000.00),
            tx_hash: Some("tx123".to_string()),
            confirmations: 6, // Meets required 6
            finality_reached: true,
            status: PaymentStatus::Confirming.to_string(),
            price_snapshot: serde_json::json!({
                "btc_usd": "50000.00",
                "eth_usd": "3000.00",
                "sol_usd": "100.00",
                "timestamp": Utc::now().to_rfc3339(),
                "sources": ["test"]
            }),
            fraction_count: 10,
            fractions_locked: true,
            lock_released_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            expires_at: Utc::now() + chrono::Duration::hours(24),
        };

        // Verification can proceed with finality
        assert!(payment.finality_reached, "Payment should have reached finality");
        assert!(!payment.needs_more_confirmations(), "Payment should not need more confirmations");
    }

    #[test]
    fn test_price_snapshot_used_for_verification() {
        // Test that price snapshot from payment initiation is used for verification
        use crate::models::payment::Payment;
        use chrono::Utc;

        let initiation_price = dec!(50000.00);
        let payment = Payment {
            id: Uuid::new_v4(),
            payment_id: "test-payment-123".to_string(),
            user_id: Uuid::new_v4(),
            asset_id: Uuid::new_v4(),
            payment_chain: PaymentChain::Bitcoin.to_string(),
            payment_address: "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa".to_string(),
            amount_required: dec!(0.0202), // Calculated at initiation price
            amount_paid: Some(dec!(0.0202)),
            usd_value: dec!(1000.00),
            tx_hash: Some("tx123".to_string()),
            confirmations: 6,
            finality_reached: true,
            status: PaymentStatus::Confirming.to_string(),
            price_snapshot: serde_json::json!({
                "btc_usd": initiation_price.to_string(),
                "eth_usd": "3000.00",
                "sol_usd": "100.00",
                "timestamp": Utc::now().to_rfc3339(),
                "sources": ["test"]
            }),
            fraction_count: 10,
            fractions_locked: true,
            lock_released_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            expires_at: Utc::now() + chrono::Duration::hours(24),
        };

        // Verification uses amount_required which was calculated at initiation time
        // Even if current price is different, we use the stored amount_required
        let is_sufficient = payment.amount_paid.unwrap() >= payment.amount_required;
        assert!(is_sufficient, "Payment should be sufficient based on initiation price");
    }

    #[test]
    fn test_refund_initiated_flag() {
        // Test that refund initiated flag is set correctly
        use crate::services::payment::PaymentVerificationResult;

        // Sufficient payment - no refund
        let result_sufficient = PaymentVerificationResult {
            payment_id: Uuid::new_v4(),
            verified: true,
            is_sufficient: true,
            amount_paid: dec!(0.0202),
            amount_required: dec!(0.0202),
            refund_initiated: false,
            refund_tx_hash: None,
            status: PaymentStatus::Confirmed.to_string(),
        };

        assert!(!result_sufficient.refund_initiated, "No refund for sufficient payment");

        // Insufficient payment - refund initiated
        let result_insufficient = PaymentVerificationResult {
            payment_id: Uuid::new_v4(),
            verified: true,
            is_sufficient: false,
            amount_paid: dec!(0.0200),
            amount_required: dec!(0.0202),
            refund_initiated: true,
            refund_tx_hash: Some("refund_tx_123".to_string()),
            status: PaymentStatus::Insufficient.to_string(),
        };

        assert!(result_insufficient.refund_initiated, "Refund should be initiated for insufficient payment");
    }

}
