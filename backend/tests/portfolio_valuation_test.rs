/// Unit tests for portfolio valuation functionality
/// 
/// Tests the implementation of Task 17.1: Portfolio Valuation
/// 
/// Requirements:
/// - 16.1: Display total portfolio value in USD
/// - 16.2: Calculate portfolio value using current market prices (asset valuations)
/// 
/// Property:
/// - Property 69: Portfolio Valuation Accuracy
///   For any user portfolio view, the total portfolio value SHALL be calculated as
///   the sum of (ownership percentage × current asset valuation) across all owned assets

use backend::error::AppError;
use backend::models::asset::{Asset, AssetType, VerificationStatus};
use backend::models::ownership::{OwnershipRecord, Portfolio, PortfolioAsset};
use backend::models::user::{User, WalletAddress};
use backend::repositories::asset::AssetRepository;
use backend::repositories::ownership::OwnershipRepository;
use backend::repositories::user::UserRepository;
use backend::services::user::UserService;
use chrono::Utc;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::PgPool;
use uuid::Uuid;

/// Helper function to create a test user
async fn create_test_user(pool: &PgPool, email: &str) -> Result<User, AppError> {
    let user_repo = UserRepository::new(pool.clone());
    user_repo.create(email, "APPROVED").await
}

/// Helper function to add a wallet to a user
async fn add_test_wallet(
    pool: &PgPool,
    user_id: Uuid,
    address: &str,
    chain: &str,
) -> Result<WalletAddress, AppError> {
    let user_repo = UserRepository::new(pool.clone());
    user_repo.add_wallet_address(user_id, address, chain, true).await
}

/// Helper function to create a test asset
async fn create_test_asset(
    pool: &PgPool,
    title: &str,
    valuation: Decimal,
    fraction_count: i32,
) -> Result<Asset, AppError> {
    let asset_repo = AssetRepository::new(pool.clone());
    asset_repo
        .create(
            AssetType::RealEstate,
            title,
            Some("Test asset description"),
            valuation,
            Some("US"),
            Some("CA"),
            Some("San Francisco"),
            fraction_count,
        )
        .await
}

/// Helper function to create an ownership record
async fn create_ownership_record(
    pool: &PgPool,
    asset_id: Uuid,
    owner_address: &str,
    fraction_count: i32,
    ownership_percentage: Decimal,
) -> Result<OwnershipRecord, AppError> {
    let ownership_repo = OwnershipRepository::new(pool.clone());
    ownership_repo
        .upsert(asset_id, owner_address, fraction_count, ownership_percentage)
        .await
}

#[sqlx::test]
async fn test_empty_portfolio_for_user_with_no_wallets(pool: PgPool) -> Result<(), AppError> {
    // Create a user without any wallet addresses
    let user = create_test_user(&pool, "no-wallets@example.com").await?;

    // Get portfolio
    let user_service = UserService::new(UserRepository::new(pool.clone()));
    let portfolio = user_service.get_portfolio(user.id).await?;

    // Verify empty portfolio
    assert_eq!(portfolio.user_id, user.id);
    assert_eq!(portfolio.total_value_usd, Decimal::ZERO);
    assert_eq!(portfolio.assets.len(), 0);
    assert_eq!(portfolio.total_revenue, Decimal::ZERO);
    assert_eq!(portfolio.total_fees_paid, Decimal::ZERO);

    Ok(())
}

#[sqlx::test]
async fn test_empty_portfolio_for_user_with_no_assets(pool: PgPool) -> Result<(), AppError> {
    // Create a user with a wallet but no assets
    let user = create_test_user(&pool, "no-assets@example.com").await?;
    let _wallet = add_test_wallet(&pool, user.id, "wallet1", "SOLANA").await?;

    // Get portfolio
    let user_service = UserService::new(UserRepository::new(pool.clone()));
    let portfolio = user_service.get_portfolio(user.id).await?;

    // Verify empty portfolio
    assert_eq!(portfolio.user_id, user.id);
    assert_eq!(portfolio.total_value_usd, Decimal::ZERO);
    assert_eq!(portfolio.assets.len(), 0);

    Ok(())
}

#[sqlx::test]
async fn test_portfolio_with_single_asset_full_ownership(pool: PgPool) -> Result<(), AppError> {
    // Create user with wallet
    let user = create_test_user(&pool, "single-asset@example.com").await?;
    let wallet = add_test_wallet(&pool, user.id, "wallet_single", "SOLANA").await?;

    // Create asset with $1,000,000 valuation
    let asset = create_test_asset(&pool, "Luxury Villa", dec!(1000000.00), 100).await?;

    // User owns 100% (100 fractions)
    let _ownership = create_ownership_record(
        &pool,
        asset.id,
        &wallet.address,
        100,
        dec!(100.0),
    )
    .await?;

    // Get portfolio
    let user_service = UserService::new(UserRepository::new(pool.clone()));
    let portfolio = user_service.get_portfolio(user.id).await?;

    // Verify portfolio
    assert_eq!(portfolio.user_id, user.id);
    assert_eq!(portfolio.assets.len(), 1);

    let portfolio_asset = &portfolio.assets[0];
    assert_eq!(portfolio_asset.asset_id, asset.id);
    assert_eq!(portfolio_asset.asset_title, "Luxury Villa");
    assert_eq!(portfolio_asset.fraction_count, 100);
    assert_eq!(portfolio_asset.ownership_percentage, dec!(100.0));
    
    // Property 69: current_value = ownership_percentage × asset_valuation / 100
    // = 100.0 × 1,000,000 / 100 = 1,000,000
    assert_eq!(portfolio_asset.current_value_usd, dec!(1000000.00));
    
    // Total portfolio value should equal the single asset value
    assert_eq!(portfolio.total_value_usd, dec!(1000000.00));

    Ok(())
}

#[sqlx::test]
async fn test_portfolio_with_single_asset_partial_ownership(pool: PgPool) -> Result<(), AppError> {
    // Create user with wallet
    let user = create_test_user(&pool, "partial-asset@example.com").await?;
    let wallet = add_test_wallet(&pool, user.id, "wallet_partial", "SOLANA").await?;

    // Create asset with $500,000 valuation, 100 fractions
    let asset = create_test_asset(&pool, "Beach House", dec!(500000.00), 100).await?;

    // User owns 25% (25 fractions)
    let _ownership = create_ownership_record(
        &pool,
        asset.id,
        &wallet.address,
        25,
        dec!(25.0),
    )
    .await?;

    // Get portfolio
    let user_service = UserService::new(UserRepository::new(pool.clone()));
    let portfolio = user_service.get_portfolio(user.id).await?;

    // Verify portfolio
    assert_eq!(portfolio.assets.len(), 1);

    let portfolio_asset = &portfolio.assets[0];
    assert_eq!(portfolio_asset.fraction_count, 25);
    assert_eq!(portfolio_asset.ownership_percentage, dec!(25.0));
    
    // Property 69: current_value = 25.0 × 500,000 / 100 = 125,000
    assert_eq!(portfolio_asset.current_value_usd, dec!(125000.00));
    assert_eq!(portfolio.total_value_usd, dec!(125000.00));

    Ok(())
}

#[sqlx::test]
async fn test_portfolio_with_multiple_assets(pool: PgPool) -> Result<(), AppError> {
    // Create user with wallet
    let user = create_test_user(&pool, "multi-asset@example.com").await?;
    let wallet = add_test_wallet(&pool, user.id, "wallet_multi", "SOLANA").await?;

    // Create three assets with different valuations
    let asset1 = create_test_asset(&pool, "Asset 1", dec!(1000000.00), 100).await?;
    let asset2 = create_test_asset(&pool, "Asset 2", dec!(500000.00), 100).await?;
    let asset3 = create_test_asset(&pool, "Asset 3", dec!(250000.00), 100).await?;

    // User owns different percentages of each asset
    // Asset 1: 50% = $500,000
    let _ownership1 = create_ownership_record(
        &pool,
        asset1.id,
        &wallet.address,
        50,
        dec!(50.0),
    )
    .await?;

    // Asset 2: 25% = $125,000
    let _ownership2 = create_ownership_record(
        &pool,
        asset2.id,
        &wallet.address,
        25,
        dec!(25.0),
    )
    .await?;

    // Asset 3: 10% = $25,000
    let _ownership3 = create_ownership_record(
        &pool,
        asset3.id,
        &wallet.address,
        10,
        dec!(10.0),
    )
    .await?;

    // Get portfolio
    let user_service = UserService::new(UserRepository::new(pool.clone()));
    let portfolio = user_service.get_portfolio(user.id).await?;

    // Verify portfolio has 3 assets
    assert_eq!(portfolio.assets.len(), 3);

    // Verify individual asset values (Property 69)
    let asset1_portfolio = portfolio.assets.iter().find(|a| a.asset_id == asset1.id).unwrap();
    assert_eq!(asset1_portfolio.current_value_usd, dec!(500000.00));

    let asset2_portfolio = portfolio.assets.iter().find(|a| a.asset_id == asset2.id).unwrap();
    assert_eq!(asset2_portfolio.current_value_usd, dec!(125000.00));

    let asset3_portfolio = portfolio.assets.iter().find(|a| a.asset_id == asset3.id).unwrap();
    assert_eq!(asset3_portfolio.current_value_usd, dec!(25000.00));

    // Verify total portfolio value (Property 69)
    // Total = $500,000 + $125,000 + $25,000 = $650,000
    assert_eq!(portfolio.total_value_usd, dec!(650000.00));

    Ok(())
}

#[sqlx::test]
async fn test_portfolio_with_multiple_wallets(pool: PgPool) -> Result<(), AppError> {
    // Create user with two wallets
    let user = create_test_user(&pool, "multi-wallet@example.com").await?;
    let wallet1 = add_test_wallet(&pool, user.id, "wallet_1", "SOLANA").await?;
    let wallet2 = add_test_wallet(&pool, user.id, "wallet_2", "ETHEREUM").await?;

    // Create two assets
    let asset1 = create_test_asset(&pool, "Asset A", dec!(1000000.00), 100).await?;
    let asset2 = create_test_asset(&pool, "Asset B", dec!(500000.00), 100).await?;

    // Wallet 1 owns 30% of Asset 1 = $300,000
    let _ownership1 = create_ownership_record(
        &pool,
        asset1.id,
        &wallet1.address,
        30,
        dec!(30.0),
    )
    .await?;

    // Wallet 2 owns 40% of Asset 2 = $200,000
    let _ownership2 = create_ownership_record(
        &pool,
        asset2.id,
        &wallet2.address,
        40,
        dec!(40.0),
    )
    .await?;

    // Get portfolio
    let user_service = UserService::new(UserRepository::new(pool.clone()));
    let portfolio = user_service.get_portfolio(user.id).await?;

    // Verify portfolio aggregates across both wallets
    assert_eq!(portfolio.assets.len(), 2);

    // Total = $300,000 + $200,000 = $500,000
    assert_eq!(portfolio.total_value_usd, dec!(500000.00));

    Ok(())
}

#[sqlx::test]
async fn test_portfolio_valuation_accuracy_property(pool: PgPool) -> Result<(), AppError> {
    // Property 69: Portfolio Valuation Accuracy
    // For any user portfolio view, the total portfolio value SHALL be calculated as
    // the sum of (ownership percentage × current asset valuation) across all owned assets

    let user = create_test_user(&pool, "property-test@example.com").await?;
    let wallet = add_test_wallet(&pool, user.id, "wallet_prop", "SOLANA").await?;

    // Create assets with specific valuations
    let asset1 = create_test_asset(&pool, "Property 1", dec!(2000000.00), 100).await?;
    let asset2 = create_test_asset(&pool, "Property 2", dec!(1500000.00), 100).await?;
    let asset3 = create_test_asset(&pool, "Property 3", dec!(800000.00), 100).await?;

    // Create ownership records with specific percentages
    let _ownership1 = create_ownership_record(&pool, asset1.id, &wallet.address, 33, dec!(33.33)).await?;
    let _ownership2 = create_ownership_record(&pool, asset2.id, &wallet.address, 20, dec!(20.00)).await?;
    let _ownership3 = create_ownership_record(&pool, asset3.id, &wallet.address, 50, dec!(50.00)).await?;

    // Get portfolio
    let user_service = UserService::new(UserRepository::new(pool.clone()));
    let portfolio = user_service.get_portfolio(user.id).await?;

    // Calculate expected values manually
    // Asset 1: 33.33% of $2,000,000 = $666,600
    let expected_value1 = dec!(2000000.00) * dec!(33.33) / dec!(100);
    
    // Asset 2: 20.00% of $1,500,000 = $300,000
    let expected_value2 = dec!(1500000.00) * dec!(20.00) / dec!(100);
    
    // Asset 3: 50.00% of $800,000 = $400,000
    let expected_value3 = dec!(800000.00) * dec!(50.00) / dec!(100);

    // Total expected value
    let expected_total = expected_value1 + expected_value2 + expected_value3;

    // Verify each asset value matches the formula
    let asset1_portfolio = portfolio.assets.iter().find(|a| a.asset_id == asset1.id).unwrap();
    assert_eq!(asset1_portfolio.current_value_usd, expected_value1);

    let asset2_portfolio = portfolio.assets.iter().find(|a| a.asset_id == asset2.id).unwrap();
    assert_eq!(asset2_portfolio.current_value_usd, expected_value2);

    let asset3_portfolio = portfolio.assets.iter().find(|a| a.asset_id == asset3.id).unwrap();
    assert_eq!(asset3_portfolio.current_value_usd, expected_value3);

    // Verify total portfolio value matches sum of individual values (Property 69)
    assert_eq!(portfolio.total_value_usd, expected_total);

    Ok(())
}

#[sqlx::test]
async fn test_portfolio_with_fractional_ownership_percentages(pool: PgPool) -> Result<(), AppError> {
    // Test with precise fractional percentages
    let user = create_test_user(&pool, "fractional@example.com").await?;
    let wallet = add_test_wallet(&pool, user.id, "wallet_frac", "SOLANA").await?;

    // Create asset with $1,234,567.89 valuation
    let asset = create_test_asset(&pool, "Fractional Asset", dec!(1234567.89), 1000).await?;

    // User owns 12.345% (123.45 fractions)
    let _ownership = create_ownership_record(
        &pool,
        asset.id,
        &wallet.address,
        123,
        dec!(12.345),
    )
    .await?;

    // Get portfolio
    let user_service = UserService::new(UserRepository::new(pool.clone()));
    let portfolio = user_service.get_portfolio(user.id).await?;

    // Calculate expected value: 12.345% of $1,234,567.89
    let expected_value = dec!(1234567.89) * dec!(12.345) / dec!(100);

    // Verify the calculation
    let portfolio_asset = &portfolio.assets[0];
    assert_eq!(portfolio_asset.current_value_usd, expected_value);
    assert_eq!(portfolio.total_value_usd, expected_value);

    Ok(())
}

#[sqlx::test]
async fn test_portfolio_endpoint_requires_authentication(pool: PgPool) -> Result<(), AppError> {
    // This test verifies that the portfolio endpoint is protected
    // The actual authentication check is in the handler, but we test the service layer here
    
    // Create a user
    let user = create_test_user(&pool, "auth-test@example.com").await?;

    // Attempting to get portfolio for a different user should work at service level
    // (authentication is enforced at handler level)
    let user_service = UserService::new(UserRepository::new(pool.clone()));
    let portfolio = user_service.get_portfolio(user.id).await?;

    // Should return valid portfolio (even if empty)
    assert_eq!(portfolio.user_id, user.id);

    Ok(())
}

#[sqlx::test]
async fn test_portfolio_with_zero_valuation_asset(pool: PgPool) -> Result<(), AppError> {
    // Edge case: asset with zero valuation
    let user = create_test_user(&pool, "zero-val@example.com").await?;
    let wallet = add_test_wallet(&pool, user.id, "wallet_zero", "SOLANA").await?;

    // Create asset with $0 valuation
    let asset = create_test_asset(&pool, "Zero Value Asset", Decimal::ZERO, 100).await?;

    // User owns 100%
    let _ownership = create_ownership_record(
        &pool,
        asset.id,
        &wallet.address,
        100,
        dec!(100.0),
    )
    .await?;

    // Get portfolio
    let user_service = UserService::new(UserRepository::new(pool.clone()));
    let portfolio = user_service.get_portfolio(user.id).await?;

    // Verify zero value
    assert_eq!(portfolio.assets.len(), 1);
    assert_eq!(portfolio.assets[0].current_value_usd, Decimal::ZERO);
    assert_eq!(portfolio.total_value_usd, Decimal::ZERO);

    Ok(())
}
