use backend::error::AppError;
use backend::models::asset::{Asset, AssetType, VerificationStatus};
use backend::models::ownership::OwnershipRecord;
use backend::models::revenue::{
    CoOwnerDistribution, CoOwnerDistributionStatus, CreateRevenueDistributionRequest,
    DistributionStatus, RevenueDistribution,
};
use backend::repositories::asset::AssetRepository;
use backend::repositories::ownership::OwnershipRepository;
use backend::repositories::revenue::RevenueRepository;
use backend::services::revenue::RevenueService;
use chrono::Utc;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::PgPool;
use uuid::Uuid;

/// Helper function to create a test asset
async fn create_test_asset(pool: &PgPool) -> Result<Asset, AppError> {
    let asset_repo = AssetRepository::new(pool.clone());

    let asset = asset_repo
        .create(
            AssetType::RealEstate,
            "Test Asset for Distribution",
            Some("Test asset for revenue distribution testing"),
            dec!(1000000.00),
            Some("US"),
            Some("NY"),
            Some("New York"),
            100,
            Some("test_contract_address"),
            Some("SOLANA"),
            Some("test_spv_entity"),
        )
        .await?;

    Ok(asset)
}

/// Helper function to create test co-owners
async fn create_test_co_owners(
    pool: &PgPool,
    asset_id: Uuid,
) -> Result<Vec<OwnershipRecord>, AppError> {
    let ownership_repo = OwnershipRepository::new(pool.clone());

    let co_owners = vec![
        ("owner1_address", 50, dec!(50.0)),
        ("owner2_address", 30, dec!(30.0)),
        ("owner3_address", 20, dec!(20.0)),
    ];

    let mut created_owners = Vec::new();

    for (address, fraction_count, ownership_percentage) in co_owners {
        let owner = ownership_repo
            .create(asset_id, address, fraction_count, ownership_percentage)
            .await?;
        created_owners.push(owner);
    }

    Ok(created_owners)
}

/// Test: Calculate distributions for co-owners
/// 
/// Validates: Requirements 8.2, 8.3
/// 
/// This test verifies that:
/// 1. Distribution amounts are calculated proportionally to ownership percentage
/// 2. The sum of all distributions equals the distributable amount
/// 3. Each co-owner receives the correct share
#[sqlx::test]
async fn test_calculate_distributions(pool: PgPool) -> Result<(), AppError> {
    // Setup
    let asset_repo = AssetRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());

    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Create test co-owners
    let _co_owners = create_test_co_owners(&pool, asset.id).await?;

    // Create revenue distribution
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: dec!(1000.00),
        distribution_token: "USDC".to_string(),
    };

    let distribution = revenue_service.record_revenue(request).await?;

    // Calculate distributions
    let calculated_distributions = revenue_service
        .calculate_distributions(distribution.id)
        .await?;

    // Verify
    assert_eq!(calculated_distributions.len(), 3);

    // Verify proportional distribution
    // Owner 1: 50% of 9000 = 4500
    // Owner 2: 30% of 9000 = 2700
    // Owner 3: 20% of 9000 = 1800
    let owner1_dist = calculated_distributions
        .iter()
        .find(|d| d.owner_address == "owner1_address")
        .unwrap();
    assert_eq!(owner1_dist.distribution_amount, dec!(4500.00));
    assert_eq!(owner1_dist.ownership_percentage, dec!(50.0));

    let owner2_dist = calculated_distributions
        .iter()
        .find(|d| d.owner_address == "owner2_address")
        .unwrap();
    assert_eq!(owner2_dist.distribution_amount, dec!(2700.00));
    assert_eq!(owner2_dist.ownership_percentage, dec!(30.0));

    let owner3_dist = calculated_distributions
        .iter()
        .find(|d| d.owner_address == "owner3_address")
        .unwrap();
    assert_eq!(owner3_dist.distribution_amount, dec!(1800.00));
    assert_eq!(owner3_dist.ownership_percentage, dec!(20.0));

    // Verify sum equals distributable amount
    let total_distributed: Decimal = calculated_distributions
        .iter()
        .map(|d| d.distribution_amount)
        .sum();
    assert_eq!(total_distributed, dec!(9000.00));

    Ok(())
}

/// Test: Process distribution creates co-owner distribution records
/// 
/// Validates: Requirements 8.2, 8.3
/// 
/// This test verifies that:
/// 1. Processing a distribution creates co-owner distribution records
/// 2. Each co-owner has a record with correct amounts
/// 3. Distribution status is updated to COMPLETED
#[sqlx::test]
async fn test_process_distribution(pool: PgPool) -> Result<(), AppError> {
    // Setup
    let asset_repo = AssetRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());

    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Create test co-owners
    let _co_owners = create_test_co_owners(&pool, asset.id).await?;

    // Create revenue distribution
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: dec!(1000.00),
        distribution_token: "USDC".to_string(),
    };

    let distribution = revenue_service.record_revenue(request).await?;

    // Verify initial status is PENDING
    assert!(matches!(distribution.status, DistributionStatus::Pending));

    // Process distribution
    let co_owner_distributions = revenue_service.process_distribution(distribution.id).await?;

    // Verify co-owner distributions were created
    assert_eq!(co_owner_distributions.len(), 3);

    // Verify each co-owner distribution has correct status
    for co_owner_dist in &co_owner_distributions {
        assert!(matches!(
            co_owner_dist.status,
            CoOwnerDistributionStatus::Pending
        ));
        assert!(co_owner_dist.tx_hash.is_none());
        assert!(co_owner_dist.transferred_at.is_none());
    }

    // Verify distribution status is updated to COMPLETED
    let updated_distribution = revenue_service.get_distribution(distribution.id).await?;
    assert!(matches!(
        updated_distribution.status,
        DistributionStatus::Completed
    ));

    Ok(())
}

/// Test: Get co-owner distributions
/// 
/// Validates: Requirements 8.2, 8.3
/// 
/// This test verifies that:
/// 1. Co-owner distributions can be retrieved
/// 2. All co-owners are included
/// 3. Distribution amounts are correct
#[sqlx::test]
async fn test_get_co_owner_distributions(pool: PgPool) -> Result<(), AppError> {
    // Setup
    let asset_repo = AssetRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());

    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Create test co-owners
    let _co_owners = create_test_co_owners(&pool, asset.id).await?;

    // Create and process revenue distribution
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: dec!(1000.00),
        distribution_token: "USDC".to_string(),
    };

    let distribution = revenue_service.record_revenue(request).await?;
    let _co_owner_distributions = revenue_service.process_distribution(distribution.id).await?;

    // Get co-owner distributions
    let retrieved_distributions = revenue_service
        .get_co_owner_distributions(distribution.id)
        .await?;

    // Verify
    assert_eq!(retrieved_distributions.len(), 3);

    // Verify amounts
    let total_distributed: Decimal = retrieved_distributions
        .iter()
        .map(|d| d.distribution_amount)
        .sum();
    assert_eq!(total_distributed, dec!(9000.00));

    Ok(())
}

/// Test: Update co-owner distribution status
/// 
/// Validates: Requirements 8.4
/// 
/// This test verifies that:
/// 1. Co-owner distribution status can be updated
/// 2. Transaction hash is recorded
/// 3. Transferred timestamp is set when status is COMPLETED
#[sqlx::test]
async fn test_update_co_owner_distribution_status(pool: PgPool) -> Result<(), AppError> {
    // Setup
    let asset_repo = AssetRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());

    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Create test co-owners
    let _co_owners = create_test_co_owners(&pool, asset.id).await?;

    // Create and process revenue distribution
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: dec!(1000.00),
        distribution_token: "USDC".to_string(),
    };

    let distribution = revenue_service.record_revenue(request).await?;
    let co_owner_distributions = revenue_service.process_distribution(distribution.id).await?;

    let co_owner_dist = &co_owner_distributions[0];

    // Update status to PROCESSING
    let updated_dist = revenue_repo
        .update_co_owner_distribution_status(
            co_owner_dist.id,
            CoOwnerDistributionStatus::Processing,
            None,
        )
        .await?;

    assert!(matches!(
        updated_dist.status,
        CoOwnerDistributionStatus::Processing
    ));
    assert!(updated_dist.tx_hash.is_none());
    assert!(updated_dist.transferred_at.is_none());

    // Update status to COMPLETED with transaction hash
    let tx_hash = "test_transaction_hash_123";
    let completed_dist = revenue_repo
        .update_co_owner_distribution_status(
            co_owner_dist.id,
            CoOwnerDistributionStatus::Completed,
            Some(tx_hash.to_string()),
        )
        .await?;

    assert!(matches!(
        completed_dist.status,
        CoOwnerDistributionStatus::Completed
    ));
    assert_eq!(completed_dist.tx_hash, Some(tx_hash.to_string()));
    assert!(completed_dist.transferred_at.is_some());

    Ok(())
}

/// Test: Distribution with zero fees
/// 
/// Validates: Requirements 8.2, 8.3
/// 
/// This test verifies that:
/// 1. Distributions work correctly when there are no fees
/// 2. Distributable amount equals total revenue
#[sqlx::test]
async fn test_distribution_with_zero_fees(pool: PgPool) -> Result<(), AppError> {
    // Setup
    let asset_repo = AssetRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());

    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Create test co-owners
    let _co_owners = create_test_co_owners(&pool, asset.id).await?;

    // Create revenue distribution with zero fees
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: Decimal::ZERO,
        distribution_token: "USDC".to_string(),
    };

    let distribution = revenue_service.record_revenue(request).await?;

    // Verify distributable amount equals total revenue
    assert_eq!(distribution.distributable_amount, dec!(10000.00));

    // Calculate distributions
    let calculated_distributions = revenue_service
        .calculate_distributions(distribution.id)
        .await?;

    // Verify sum equals total revenue (no fees deducted)
    let total_distributed: Decimal = calculated_distributions
        .iter()
        .map(|d| d.distribution_amount)
        .sum();
    assert_eq!(total_distributed, dec!(10000.00));

    Ok(())
}

/// Test: Distribution with single co-owner
/// 
/// Validates: Requirements 8.2, 8.3
/// 
/// This test verifies that:
/// 1. Distributions work correctly with a single co-owner
/// 2. Single co-owner receives 100% of distributable amount
#[sqlx::test]
async fn test_distribution_with_single_co_owner(pool: PgPool) -> Result<(), AppError> {
    // Setup
    let asset_repo = AssetRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());

    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Create single co-owner with 100% ownership
    let _owner = ownership_repo
        .create(asset.id, "single_owner_address", 100, dec!(100.0))
        .await?;

    // Create revenue distribution
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: dec!(1000.00),
        distribution_token: "USDC".to_string(),
    };

    let distribution = revenue_service.record_revenue(request).await?;

    // Calculate distributions
    let calculated_distributions = revenue_service
        .calculate_distributions(distribution.id)
        .await?;

    // Verify single co-owner receives 100% of distributable amount
    assert_eq!(calculated_distributions.len(), 1);
    assert_eq!(
        calculated_distributions[0].distribution_amount,
        dec!(9000.00)
    );
    assert_eq!(calculated_distributions[0].ownership_percentage, dec!(100.0));

    Ok(())
}

/// Test: Error when distribution not found
/// 
/// Validates: Error handling
#[sqlx::test]
async fn test_error_distribution_not_found(pool: PgPool) -> Result<(), AppError> {
    // Setup
    let asset_repo = AssetRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());

    let revenue_service = RevenueService::new(revenue_repo, asset_repo, ownership_repo);

    // Try to get non-existent distribution
    let result = revenue_service.get_distribution(Uuid::new_v4()).await;

    assert!(result.is_err());
    match result {
        Err(AppError::NotFound(_)) => (),
        _ => panic!("Expected NotFound error"),
    }

    Ok(())
}

/// Test: Error when no co-owners exist
/// 
/// Validates: Error handling
#[sqlx::test]
async fn test_error_no_co_owners(pool: PgPool) -> Result<(), AppError> {
    // Setup
    let asset_repo = AssetRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());

    let revenue_service = RevenueService::new(revenue_repo, asset_repo, ownership_repo);

    // Create test asset (no co-owners)
    let asset = create_test_asset(&pool).await?;

    // Create revenue distribution
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: dec!(1000.00),
        distribution_token: "USDC".to_string(),
    };

    let distribution = revenue_service.record_revenue(request).await?;

    // Try to calculate distributions (should fail - no co-owners)
    let result = revenue_service.calculate_distributions(distribution.id).await;

    assert!(result.is_err());
    match result {
        Err(AppError::ValidationError(msg)) => {
            assert!(msg.contains("No co-owners found"));
        }
        _ => panic!("Expected ValidationError"),
    }

    Ok(())
}
