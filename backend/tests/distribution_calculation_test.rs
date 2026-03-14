use backend::error::AppError;
use backend::models::asset::{Asset, AssetType, VerificationStatus};
use backend::models::ownership::OwnershipRecord;
use backend::models::revenue::{CreateRevenueDistributionRequest, DistributionStatus};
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
    let asset = sqlx::query_as::<_, Asset>(
        r#"
        INSERT INTO assets (
            asset_type, title, description, valuation,
            location_country, location_state, location_city,
            fraction_count, available_fractions,
            verification_status, created_at, updated_at
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
        RETURNING *
        "#,
    )
    .bind(AssetType::RealEstate.to_string())
    .bind("Test Asset")
    .bind("Test Description")
    .bind(dec!(1000000.00))
    .bind("US")
    .bind("NY")
    .bind("New York")
    .bind(100)
    .bind(0)
    .bind(VerificationStatus::Verified.to_string())
    .bind(Utc::now())
    .bind(Utc::now())
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(asset)
}

/// Helper function to create ownership records
async fn create_ownership_records(
    pool: &PgPool,
    asset_id: Uuid,
    owners: Vec<(&str, i32, Decimal)>, // (address, fraction_count, ownership_percentage)
) -> Result<Vec<OwnershipRecord>, AppError> {
    let mut records = Vec::new();

    for (address, fraction_count, ownership_percentage) in owners {
        let record = sqlx::query_as::<_, OwnershipRecord>(
            r#"
            INSERT INTO ownership_records (
                asset_id, owner_address, fraction_count, ownership_percentage,
                acquired_at, updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING *
            "#,
        )
        .bind(asset_id)
        .bind(address)
        .bind(fraction_count)
        .bind(ownership_percentage)
        .bind(Utc::now())
        .bind(Utc::now())
        .fetch_one(pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        records.push(record);
    }

    Ok(records)
}

#[sqlx::test]
async fn test_calculate_distributions_equal_ownership(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Create 3 co-owners with equal ownership (33.33% each)
    create_ownership_records(
        &pool,
        asset.id,
        vec![
            ("0xOwner1", 33, dec!(33.33)),
            ("0xOwner2", 33, dec!(33.33)),
            ("0xOwner3", 34, dec!(33.34)),
        ],
    )
    .await?;

    // Initialize services
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Record revenue
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: dec!(1000.00),
        distribution_token: "USDC".to_string(),
    };
    let distribution = revenue_service.record_revenue(request).await?;

    // Calculate distributions
    let calculated = revenue_service
        .calculate_distributions(distribution.id)
        .await?;

    // Verify 3 distributions were calculated
    assert_eq!(calculated.len(), 3);

    // Verify distribution amounts are proportional
    // Distributable amount = 10000 - 1000 = 9000
    // Owner1: 9000 * 0.3333 = 2999.70
    // Owner2: 9000 * 0.3333 = 2999.70
    // Owner3: 9000 * 0.3334 = 3000.60
    let owner1_dist = calculated
        .iter()
        .find(|d| d.owner_address == "0xOwner1")
        .unwrap();
    assert_eq!(owner1_dist.distribution_amount, dec!(2999.70));

    let owner2_dist = calculated
        .iter()
        .find(|d| d.owner_address == "0xOwner2")
        .unwrap();
    assert_eq!(owner2_dist.distribution_amount, dec!(2999.70));

    let owner3_dist = calculated
        .iter()
        .find(|d| d.owner_address == "0xOwner3")
        .unwrap();
    assert_eq!(owner3_dist.distribution_amount, dec!(3000.60));

    // Verify total equals distributable amount
    let total: Decimal = calculated.iter().map(|d| d.distribution_amount).sum();
    assert_eq!(total, dec!(9000.00));

    Ok(())
}

#[sqlx::test]
async fn test_calculate_distributions_unequal_ownership(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Create 3 co-owners with unequal ownership
    create_ownership_records(
        &pool,
        asset.id,
        vec![
            ("0xOwner1", 50, dec!(50.00)), // 50%
            ("0xOwner2", 30, dec!(30.00)), // 30%
            ("0xOwner3", 20, dec!(20.00)), // 20%
        ],
    )
    .await?;

    // Initialize services
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Record revenue
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(20000.00),
        total_fees: dec!(2000.00),
        distribution_token: "USDC".to_string(),
    };
    let distribution = revenue_service.record_revenue(request).await?;

    // Calculate distributions
    let calculated = revenue_service
        .calculate_distributions(distribution.id)
        .await?;

    // Verify distribution amounts are proportional
    // Distributable amount = 20000 - 2000 = 18000
    // Owner1: 18000 * 0.50 = 9000
    // Owner2: 18000 * 0.30 = 5400
    // Owner3: 18000 * 0.20 = 3600
    let owner1_dist = calculated
        .iter()
        .find(|d| d.owner_address == "0xOwner1")
        .unwrap();
    assert_eq!(owner1_dist.distribution_amount, dec!(9000.00));

    let owner2_dist = calculated
        .iter()
        .find(|d| d.owner_address == "0xOwner2")
        .unwrap();
    assert_eq!(owner2_dist.distribution_amount, dec!(5400.00));

    let owner3_dist = calculated
        .iter()
        .find(|d| d.owner_address == "0xOwner3")
        .unwrap();
    assert_eq!(owner3_dist.distribution_amount, dec!(3600.00));

    // Verify total equals distributable amount
    let total: Decimal = calculated.iter().map(|d| d.distribution_amount).sum();
    assert_eq!(total, dec!(18000.00));

    Ok(())
}

#[sqlx::test]
async fn test_calculate_distributions_with_zero_fees(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Create 2 co-owners
    create_ownership_records(
        &pool,
        asset.id,
        vec![
            ("0xOwner1", 60, dec!(60.00)),
            ("0xOwner2", 40, dec!(40.00)),
        ],
    )
    .await?;

    // Initialize services
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Record revenue with zero fees
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(5000.00),
        total_fees: Decimal::ZERO,
        distribution_token: "USDC".to_string(),
    };
    let distribution = revenue_service.record_revenue(request).await?;

    // Calculate distributions
    let calculated = revenue_service
        .calculate_distributions(distribution.id)
        .await?;

    // Verify full revenue is distributed
    // Owner1: 5000 * 0.60 = 3000
    // Owner2: 5000 * 0.40 = 2000
    let owner1_dist = calculated
        .iter()
        .find(|d| d.owner_address == "0xOwner1")
        .unwrap();
    assert_eq!(owner1_dist.distribution_amount, dec!(3000.00));

    let owner2_dist = calculated
        .iter()
        .find(|d| d.owner_address == "0xOwner2")
        .unwrap();
    assert_eq!(owner2_dist.distribution_amount, dec!(2000.00));

    Ok(())
}

#[sqlx::test]
async fn test_calculate_distributions_no_co_owners(pool: PgPool) -> Result<(), AppError> {
    // Create test asset with no co-owners
    let asset = create_test_asset(&pool).await?;

    // Initialize services
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Record revenue
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: dec!(1000.00),
        distribution_token: "USDC".to_string(),
    };
    let distribution = revenue_service.record_revenue(request).await?;

    // Attempt to calculate distributions
    let result = revenue_service
        .calculate_distributions(distribution.id)
        .await;

    // Verify error
    assert!(result.is_err());
    match result {
        Err(AppError::ValidationError(msg)) => {
            assert_eq!(msg, "No co-owners found for asset");
        }
        _ => panic!("Expected ValidationError"),
    }

    Ok(())
}

#[sqlx::test]
async fn test_process_distribution_success(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Create co-owners
    create_ownership_records(
        &pool,
        asset.id,
        vec![
            ("0xOwner1", 50, dec!(50.00)),
            ("0xOwner2", 50, dec!(50.00)),
        ],
    )
    .await?;

    // Initialize services
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Record revenue
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: dec!(1000.00),
        distribution_token: "USDC".to_string(),
    };
    let distribution = revenue_service.record_revenue(request).await?;

    // Process distribution
    let co_owner_dists = revenue_service.process_distribution(distribution.id).await?;

    // Verify co-owner distributions were created
    assert_eq!(co_owner_dists.len(), 2);

    // Verify amounts
    let owner1_dist = co_owner_dists
        .iter()
        .find(|d| d.owner_address == "0xOwner1")
        .unwrap();
    assert_eq!(owner1_dist.distribution_amount, dec!(4500.00));

    let owner2_dist = co_owner_dists
        .iter()
        .find(|d| d.owner_address == "0xOwner2")
        .unwrap();
    assert_eq!(owner2_dist.distribution_amount, dec!(4500.00));

    // Verify distribution status was updated to COMPLETED
    let updated_dist = revenue_repo.find_by_id(distribution.id).await?.unwrap();
    assert!(matches!(updated_dist.status, DistributionStatus::Completed));

    Ok(())
}

#[sqlx::test]
async fn test_process_distribution_not_pending(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Create co-owners
    create_ownership_records(
        &pool,
        asset.id,
        vec![("0xOwner1", 100, dec!(100.00))],
    )
    .await?;

    // Initialize services
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Record revenue
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: dec!(1000.00),
        distribution_token: "USDC".to_string(),
    };
    let distribution = revenue_service.record_revenue(request).await?;

    // Mark as completed
    revenue_repo.mark_completed(distribution.id).await?;

    // Attempt to process again
    let result = revenue_service.process_distribution(distribution.id).await;

    // Verify error
    assert!(result.is_err());
    match result {
        Err(AppError::ValidationError(msg)) => {
            assert!(msg.contains("not in PENDING status"));
        }
        _ => panic!("Expected ValidationError"),
    }

    Ok(())
}

#[sqlx::test]
async fn test_process_pending_distributions(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Create co-owners
    create_ownership_records(
        &pool,
        asset.id,
        vec![
            ("0xOwner1", 50, dec!(50.00)),
            ("0xOwner2", 50, dec!(50.00)),
        ],
    )
    .await?;

    // Initialize services
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Record multiple revenue distributions
    for i in 1..=3 {
        let request = CreateRevenueDistributionRequest {
            asset_id: asset.id,
            distribution_period: format!("2024-Q{}", i),
            total_revenue: dec!(10000.00),
            total_fees: dec!(1000.00),
            distribution_token: "USDC".to_string(),
        };
        revenue_service.record_revenue(request).await?;
    }

    // Process all pending distributions
    let processed_ids = revenue_service.process_pending_distributions().await?;

    // Verify all 3 were processed
    assert_eq!(processed_ids.len(), 3);

    // Verify all distributions are now COMPLETED
    for id in processed_ids {
        let dist = revenue_repo.find_by_id(id).await?.unwrap();
        assert!(matches!(dist.status, DistributionStatus::Completed));
    }

    Ok(())
}

#[sqlx::test]
async fn test_get_co_owner_distributions(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Create co-owners
    create_ownership_records(
        &pool,
        asset.id,
        vec![
            ("0xOwner1", 60, dec!(60.00)),
            ("0xOwner2", 40, dec!(40.00)),
        ],
    )
    .await?;

    // Initialize services
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Record and process revenue
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: dec!(1000.00),
        distribution_token: "USDC".to_string(),
    };
    let distribution = revenue_service.record_revenue(request).await?;
    revenue_service.process_distribution(distribution.id).await?;

    // Get co-owner distributions
    let co_owner_dists = revenue_service
        .get_co_owner_distributions(distribution.id)
        .await?;

    // Verify we got 2 distributions
    assert_eq!(co_owner_dists.len(), 2);

    // Verify they're ordered by amount (descending)
    assert!(co_owner_dists[0].distribution_amount >= co_owner_dists[1].distribution_amount);

    Ok(())
}

#[sqlx::test]
async fn test_distribution_calculation_property_sum_equals_distributable(
    pool: PgPool,
) -> Result<(), AppError> {
    // Property: Sum of all co-owner distributions should equal distributable amount
    // This tests Property 39 from the design document

    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Create co-owners with various ownership percentages
    create_ownership_records(
        &pool,
        asset.id,
        vec![
            ("0xOwner1", 25, dec!(25.00)),
            ("0xOwner2", 35, dec!(35.00)),
            ("0xOwner3", 15, dec!(15.00)),
            ("0xOwner4", 25, dec!(25.00)),
        ],
    )
    .await?;

    // Initialize services
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Record revenue
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(50000.00),
        total_fees: dec!(5000.00),
        distribution_token: "USDC".to_string(),
    };
    let distribution = revenue_service.record_revenue(request).await?;

    // Calculate distributions
    let calculated = revenue_service
        .calculate_distributions(distribution.id)
        .await?;

    // Verify sum equals distributable amount
    let total: Decimal = calculated.iter().map(|d| d.distribution_amount).sum();
    let expected_distributable = dec!(50000.00) - dec!(5000.00);
    assert_eq!(total, expected_distributable);

    Ok(())
}
