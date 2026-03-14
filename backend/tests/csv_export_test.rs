// Unit tests for CSV export functionality
// Task 17.7: Implement CSV export
// Requirements: 16.7 - CSV export of all transactions for external analysis
// Property 72: CSV Export Validity

use co_ownership_marketplace::error::AppError;
use co_ownership_marketplace::models::payment::{PaymentChain, PaymentStatus};
use co_ownership_marketplace::models::market::OrderStatus;
use co_ownership_marketplace::repositories::user::UserRepository;
use co_ownership_marketplace::repositories::payment::PaymentRepository;
use co_ownership_marketplace::repositories::asset::AssetRepository;
use co_ownership_marketplace::repositories::market::MarketRepository;
use co_ownership_marketplace::repositories::revenue::RevenueRepository;
use co_ownership_marketplace::services::user::UserService;
use rust_decimal_macros::dec;
use sqlx::PgPool;
use uuid::Uuid;

/// Helper function to create test database pool
async fn setup_test_db() -> PgPool {
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost/co_ownership_test".to_string());
    
    PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to test database")
}

/// Helper function to create a test user
async fn create_test_user(pool: &PgPool) -> Result<Uuid, AppError> {
    let user_repo = UserRepository::new(pool.clone());
    let user = user_repo.create(
        &format!("test_{}@example.com", Uuid::new_v4()),
        "APPROVED",
    ).await?;
    
    // Add a wallet address
    user_repo.add_wallet_address(
        user.id,
        &format!("wallet_{}", Uuid::new_v4().to_string().replace('-', "")),
        "SOLANA",
        true,
    ).await?;
    
    Ok(user.id)
}

/// Helper function to create a test asset
async fn create_test_asset(pool: &PgPool, title: &str) -> Result<Uuid, AppError> {
    let asset_repo = AssetRepository::new(pool.clone());
    let asset = asset_repo.create(
        "REAL_ESTATE",
        title,
        "Test asset description",
        dec!(1000000.00),
        Some("US"),
        Some("CA"),
        Some("San Francisco"),
        100,
        100,
    ).await?;
    
    Ok(asset.id)
}

#[tokio::test]
async fn test_csv_export_with_no_transactions() {
    let pool = setup_test_db().await;
    let user_id = create_test_user(&pool).await.expect("Failed to create test user");
    
    let user_repo = UserRepository::new(pool.clone());
    let user_service = UserService::new(user_repo);
    
    let csv = user_service.export_transactions_csv(user_id).await
        .expect("Failed to export CSV");
    
    // Should have header row
    assert!(csv.starts_with("Transaction Type,Date,Asset ID,Asset Title,Amount,Currency,Status,Transaction Hash,Notes\n"));
    
    // Should only have header (no transactions)
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines.len(), 1, "CSV should only contain header row when no transactions exist");
}

#[tokio::test]
async fn test_csv_export_with_payment_transactions() {
    let pool = setup_test_db().await;
    let user_id = create_test_user(&pool).await.expect("Failed to create test user");
    let asset_id = create_test_asset(&pool, "Test Property").await.expect("Failed to create test asset");
    
    // Create a payment transaction
    let payment_repo = PaymentRepository::new(pool.clone());
    let payment = payment_repo.create(
        &format!("payment_{}", Uuid::new_v4()),
        user_id,
        asset_id,
        PaymentChain::Solana,
        "test_payment_address",
        dec!(100.0),
        dec!(10000.0),
        &co_ownership_marketplace::models::payment::CryptoPrices {
            btc_usd: dec!(50000.0),
            eth_usd: dec!(3000.0),
            sol_usd: dec!(100.0),
            timestamp: chrono::Utc::now(),
            sources: vec!["test".to_string()],
        },
        chrono::Utc::now() + chrono::Duration::hours(1),
        10,
    ).await.expect("Failed to create payment");
    
    // Update payment to completed status
    payment_repo.update_status(payment.id, PaymentStatus::Completed).await
        .expect("Failed to update payment status");
    
    let user_repo = UserRepository::new(pool.clone());
    let user_service = UserService::new(user_repo);
    
    let csv = user_service.export_transactions_csv(user_id).await
        .expect("Failed to export CSV");
    
    // Verify CSV structure
    let lines: Vec<&str> = csv.lines().collect();
    assert!(lines.len() >= 2, "CSV should contain header and at least one payment transaction");
    
    // Verify header
    assert!(lines[0].starts_with("Transaction Type,Date,Asset ID"));
    
    // Verify payment transaction is included
    let payment_line = lines.iter().find(|line| line.starts_with("Payment,"));
    assert!(payment_line.is_some(), "CSV should contain payment transaction");
    
    let payment_line = payment_line.unwrap();
    assert!(payment_line.contains(&asset_id.to_string()), "Payment line should contain asset ID");
    assert!(payment_line.contains("Test Property"), "Payment line should contain asset title");
    assert!(payment_line.contains("SOLANA"), "Payment line should contain payment chain");
    assert!(payment_line.contains("COMPLETED"), "Payment line should contain status");
}

#[tokio::test]
async fn test_csv_export_with_market_trades() {
    let pool = setup_test_db().await;
    let user_id = create_test_user(&pool).await.expect("Failed to create test user");
    let asset_id = create_test_asset(&pool, "Market Test Property").await.expect("Failed to create test asset");
    
    // Get user's wallet address
    let user_repo = UserRepository::new(pool.clone());
    let wallets = user_repo.get_wallet_addresses(user_id).await
        .expect("Failed to get wallet addresses");
    let seller_address = &wallets[0].address;
    
    // Create a market order
    let market_repo = MarketRepository::new(pool.clone());
    let order = market_repo.create_order(
        1,
        seller_address,
        asset_id,
        "test_mint",
        "test_escrow",
        10,
        1000,
        "USDC",
        "test_order_address",
    ).await.expect("Failed to create market order");
    
    // Update order to filled status
    market_repo.update_order_status(order.id, OrderStatus::Filled).await
        .expect("Failed to update order status");
    
    let user_service = UserService::new(user_repo);
    
    let csv = user_service.export_transactions_csv(user_id).await
        .expect("Failed to export CSV");
    
    // Verify CSV contains market trade
    let lines: Vec<&str> = csv.lines().collect();
    let market_line = lines.iter().find(|line| line.starts_with("Market Sale,"));
    assert!(market_line.is_some(), "CSV should contain market sale transaction");
    
    let market_line = market_line.unwrap();
    assert!(market_line.contains(&asset_id.to_string()), "Market line should contain asset ID");
    assert!(market_line.contains("Market Test Property"), "Market line should contain asset title");
    assert!(market_line.contains("FILLED"), "Market line should contain status");
}

#[tokio::test]
async fn test_csv_export_with_revenue_distributions() {
    let pool = setup_test_db().await;
    let user_id = create_test_user(&pool).await.expect("Failed to create test user");
    let asset_id = create_test_asset(&pool, "Revenue Test Property").await.expect("Failed to create test asset");
    
    // Get user's wallet address
    let user_repo = UserRepository::new(pool.clone());
    let wallets = user_repo.get_wallet_addresses(user_id).await
        .expect("Failed to get wallet addresses");
    let owner_address = &wallets[0].address;
    
    // Create a revenue distribution
    let revenue_repo = RevenueRepository::new(pool.clone());
    let distribution = revenue_repo.create(
        asset_id,
        "2024-Q1",
        dec!(10000.0),
        dec!(1000.0),
        "USDC",
    ).await.expect("Failed to create revenue distribution");
    
    // Create co-owner distribution
    let distributions = vec![
        co_ownership_marketplace::models::revenue::CalculatedDistribution {
            owner_address: owner_address.clone(),
            ownership_percentage: dec!(10.0),
            distribution_amount: dec!(900.0),
        }
    ];
    
    revenue_repo.create_co_owner_distributions(distribution.id, distributions).await
        .expect("Failed to create co-owner distributions");
    
    // Mark distribution as completed
    revenue_repo.mark_completed(distribution.id).await
        .expect("Failed to mark distribution as completed");
    
    let user_service = UserService::new(user_repo);
    
    let csv = user_service.export_transactions_csv(user_id).await
        .expect("Failed to export CSV");
    
    // Verify CSV contains revenue distribution
    let lines: Vec<&str> = csv.lines().collect();
    let revenue_line = lines.iter().find(|line| line.starts_with("Revenue Distribution,"));
    assert!(revenue_line.is_some(), "CSV should contain revenue distribution transaction");
    
    let revenue_line = revenue_line.unwrap();
    assert!(revenue_line.contains(&asset_id.to_string()), "Revenue line should contain asset ID");
    assert!(revenue_line.contains("Revenue Test Property"), "Revenue line should contain asset title");
    assert!(revenue_line.contains("USDC"), "Revenue line should contain distribution token");
    assert!(revenue_line.contains("2024-Q1"), "Revenue line should contain distribution period");
}

#[tokio::test]
async fn test_csv_export_with_all_transaction_types() {
    let pool = setup_test_db().await;
    let user_id = create_test_user(&pool).await.expect("Failed to create test user");
    let asset_id = create_test_asset(&pool, "Complete Test Property").await.expect("Failed to create test asset");
    
    // Get user's wallet address
    let user_repo = UserRepository::new(pool.clone());
    let wallets = user_repo.get_wallet_addresses(user_id).await
        .expect("Failed to get wallet addresses");
    let wallet_address = &wallets[0].address;
    
    // Create payment
    let payment_repo = PaymentRepository::new(pool.clone());
    let payment = payment_repo.create(
        &format!("payment_{}", Uuid::new_v4()),
        user_id,
        asset_id,
        PaymentChain::Ethereum,
        "test_payment_address",
        dec!(2.5),
        dec!(7500.0),
        &co_ownership_marketplace::models::payment::CryptoPrices {
            btc_usd: dec!(50000.0),
            eth_usd: dec!(3000.0),
            sol_usd: dec!(100.0),
            timestamp: chrono::Utc::now(),
            sources: vec!["test".to_string()],
        },
        chrono::Utc::now() + chrono::Duration::hours(1),
        5,
    ).await.expect("Failed to create payment");
    payment_repo.update_status(payment.id, PaymentStatus::Completed).await
        .expect("Failed to update payment status");
    
    // Create market order
    let market_repo = MarketRepository::new(pool.clone());
    let order = market_repo.create_order(
        1,
        wallet_address,
        asset_id,
        "test_mint",
        "test_escrow",
        5,
        2000,
        "USDC",
        "test_order_address",
    ).await.expect("Failed to create market order");
    market_repo.update_order_status(order.id, OrderStatus::Filled).await
        .expect("Failed to update order status");
    
    // Create revenue distribution
    let revenue_repo = RevenueRepository::new(pool.clone());
    let distribution = revenue_repo.create(
        asset_id,
        "2024-Q2",
        dec!(5000.0),
        dec!(500.0),
        "USDC",
    ).await.expect("Failed to create revenue distribution");
    
    let distributions = vec![
        co_ownership_marketplace::models::revenue::CalculatedDistribution {
            owner_address: wallet_address.clone(),
            ownership_percentage: dec!(5.0),
            distribution_amount: dec!(225.0),
        }
    ];
    
    revenue_repo.create_co_owner_distributions(distribution.id, distributions).await
        .expect("Failed to create co-owner distributions");
    revenue_repo.mark_completed(distribution.id).await
        .expect("Failed to mark distribution as completed");
    
    let user_service = UserService::new(user_repo);
    
    let csv = user_service.export_transactions_csv(user_id).await
        .expect("Failed to export CSV");
    
    // Verify CSV contains all transaction types
    let lines: Vec<&str> = csv.lines().collect();
    
    // Should have header + 3 transactions
    assert!(lines.len() >= 4, "CSV should contain header and 3 transactions");
    
    // Verify each transaction type is present
    let has_payment = lines.iter().any(|line| line.starts_with("Payment,"));
    let has_market = lines.iter().any(|line| line.starts_with("Market Sale,"));
    let has_revenue = lines.iter().any(|line| line.starts_with("Revenue Distribution,"));
    
    assert!(has_payment, "CSV should contain payment transaction");
    assert!(has_market, "CSV should contain market sale transaction");
    assert!(has_revenue, "CSV should contain revenue distribution transaction");
}

#[tokio::test]
async fn test_csv_export_escapes_special_characters() {
    let pool = setup_test_db().await;
    let user_id = create_test_user(&pool).await.expect("Failed to create test user");
    
    // Create asset with special characters in title
    let asset_repo = AssetRepository::new(pool.clone());
    let asset = asset_repo.create(
        "REAL_ESTATE",
        "Property with \"quotes\", commas, and\nnewlines",
        "Test description",
        dec!(1000000.0),
        Some("US"),
        Some("CA"),
        Some("San Francisco"),
        100,
        100,
    ).await.expect("Failed to create asset");
    
    // Create payment for this asset
    let payment_repo = PaymentRepository::new(pool.clone());
    let payment = payment_repo.create(
        &format!("payment_{}", Uuid::new_v4()),
        user_id,
        asset.id,
        PaymentChain::Bitcoin,
        "test_payment_address",
        dec!(0.2),
        dec!(10000.0),
        &co_ownership_marketplace::models::payment::CryptoPrices {
            btc_usd: dec!(50000.0),
            eth_usd: dec!(3000.0),
            sol_usd: dec!(100.0),
            timestamp: chrono::Utc::now(),
            sources: vec!["test".to_string()],
        },
        chrono::Utc::now() + chrono::Duration::hours(1),
        1,
    ).await.expect("Failed to create payment");
    payment_repo.update_status(payment.id, PaymentStatus::Completed).await
        .expect("Failed to update payment status");
    
    let user_repo = UserRepository::new(pool.clone());
    let user_service = UserService::new(user_repo);
    
    let csv = user_service.export_transactions_csv(user_id).await
        .expect("Failed to export CSV");
    
    // Verify CSV properly escapes special characters
    // The asset title should be quoted and internal quotes should be doubled
    assert!(csv.contains("\"Property with \"\"quotes\"\", commas, and\nnewlines\"") ||
            csv.contains("Property with \"\"quotes\"\", commas, and\nnewlines"),
            "CSV should properly escape special characters in asset title");
}

#[tokio::test]
async fn test_csv_export_valid_format() {
    let pool = setup_test_db().await;
    let user_id = create_test_user(&pool).await.expect("Failed to create test user");
    let asset_id = create_test_asset(&pool, "Format Test Property").await.expect("Failed to create test asset");
    
    // Create a payment
    let payment_repo = PaymentRepository::new(pool.clone());
    let payment = payment_repo.create(
        &format!("payment_{}", Uuid::new_v4()),
        user_id,
        asset_id,
        PaymentChain::Solana,
        "test_payment_address",
        dec!(50.0),
        dec!(5000.0),
        &co_ownership_marketplace::models::payment::CryptoPrices {
            btc_usd: dec!(50000.0),
            eth_usd: dec!(3000.0),
            sol_usd: dec!(100.0),
            timestamp: chrono::Utc::now(),
            sources: vec!["test".to_string()],
        },
        chrono::Utc::now() + chrono::Duration::hours(1),
        5,
    ).await.expect("Failed to create payment");
    payment_repo.update_status(payment.id, PaymentStatus::Completed).await
        .expect("Failed to update payment status");
    
    let user_repo = UserRepository::new(pool.clone());
    let user_service = UserService::new(user_repo);
    
    let csv = user_service.export_transactions_csv(user_id).await
        .expect("Failed to export CSV");
    
    // Property 72: CSV Export Validity
    // Verify CSV has valid format with headers
    let lines: Vec<&str> = csv.lines().collect();
    
    // Should have at least header and one data row
    assert!(lines.len() >= 2, "CSV should have header and data rows");
    
    // Verify header has all required columns
    let header = lines[0];
    assert!(header.contains("Transaction Type"), "Header should contain 'Transaction Type'");
    assert!(header.contains("Date"), "Header should contain 'Date'");
    assert!(header.contains("Asset ID"), "Header should contain 'Asset ID'");
    assert!(header.contains("Asset Title"), "Header should contain 'Asset Title'");
    assert!(header.contains("Amount"), "Header should contain 'Amount'");
    assert!(header.contains("Currency"), "Header should contain 'Currency'");
    assert!(header.contains("Status"), "Header should contain 'Status'");
    assert!(header.contains("Transaction Hash"), "Header should contain 'Transaction Hash'");
    assert!(header.contains("Notes"), "Header should contain 'Notes'");
    
    // Verify each data row has the correct number of fields (9 fields)
    for (i, line) in lines.iter().enumerate().skip(1) {
        let fields: Vec<&str> = line.split(',').collect();
        // Note: This is a simplified check. In reality, CSV parsing is more complex
        // due to quoted fields that may contain commas
        assert!(fields.len() >= 9, "Row {} should have at least 9 fields", i);
    }
}

#[tokio::test]
async fn test_csv_export_unauthorized_user() {
    let pool = setup_test_db().await;
    
    // Try to export CSV for non-existent user
    let non_existent_user_id = Uuid::new_v4();
    
    let user_repo = UserRepository::new(pool.clone());
    let user_service = UserService::new(user_repo);
    
    let result = user_service.export_transactions_csv(non_existent_user_id).await;
    
    // Should return error for non-existent user
    assert!(result.is_err(), "Should return error for non-existent user");
    
    match result {
        Err(AppError::NotFound(_)) => {
            // Expected error type
        }
        _ => panic!("Expected NotFound error"),
    }
}
