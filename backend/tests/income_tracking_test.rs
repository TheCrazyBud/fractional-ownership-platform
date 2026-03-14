// Income Tracking Tests
// Tests for Task 17.5: Implement income tracking
//
// Requirements:
// - 16.5: Automatically update on revenue distributions, track cumulative income per asset
//
// Property 71: Income Tracking Update
// For any revenue distribution to a user, the user's income tracking SHALL be automatically
// updated to reflect the distribution amount and timestamp.

use backend::error::AppError;
use backend::models::asset::{Asset, AssetType, VerificationStatus};
use backend::models::ownership::OwnershipRecord;
use backend::models::revenue::{CoOwnerDistributionStatus, CreateRevenueDistributionRequest};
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
async fn create_test_asset(pool: &PgPool, title: &str) -> Result<Asset, AppError> {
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
    .bind(title)
    .bind("Test Description")
    .bind(dec!(1000000.00))
    .bind("US")
    .bind("NY")
    .bind("New York")
    .bind(100)
    .bind(100)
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
    owners: Vec<(&str, i32, Decimal)>,
) -> Result<Vec<OwnershipRecord>, AppError> {
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let mut records = Vec::new();

    for (address, fraction_count, ownership_percentage) in owners {
        let record = ownership_repo
            .upsert(asset_id, address, fraction_count, ownership_percentage)
            .await?;
        records.push(record);
    }

    Ok(records)
}

#[sqlx::test]
async fn test_income_tracking_single_distribution(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool, "Test Asset 1").await?;

    // Create ownership records
    let owner1 = "0xOwner1";
    let owner2 = "0xOwner2";
    create_ownership_records(
        &pool,
        asset.id,
        vec![
            (owner1, 60, dec!(60.0)),
            (owner2, 40, dec!(40.0)),
        ],
    )
    .await?;

    // Initialize service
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
    revenue_service.process_distribution(distribution.id).await?;

    // Mark co-owner distributions as completed (simulating successful transfers)
    let co_owner_dists = revenue_repo
        .get_co_owner_distributions(distribution.id)
        .await?;
    
    for dist in &co_owner_dists {
        revenue_repo
            .update_co_owner_distribution_status(
                dist.id,
                CoOwnerDistributionStatus::Completed,
                Some(format!("tx_hash_{}", dist.id)),
            )
            .await?;
    }

    // Mark parent distribution as completed
    revenue_repo.mark_completed(distribution.id).await?;

    // Test cumulative income for owner1
    let owner1_income = revenue_service.get_cumulative_income(owner1).await?;
    // Owner1 should receive 60% of $9,000 = $5,400
    assert_eq!(owner1_income, dec!(5400.00));

    // Test cumulative income for owner2
    let owner2_income = revenue_service.get_cumulative_income(owner2).await?;
    // Owner2 should receive 40% of $9,000 = $3,600
    assert_eq!(owner2_income, dec!(3600.00));

    // Test asset-specific income for owner1
    let owner1_asset_income = revenue_service.get_asset_income(owner1, asset.id).await?;
    assert_eq!(owner1_asset_income, dec!(5400.00));

    // Test income history
    let owner1_history = revenue_service.get_income_history(owner1).await?;
    assert_eq!(owner1_history.len(), 1);
    assert_eq!(owner1_history[0].distribution_amount, dec!(5400.00));
    assert!(owner1_history[0].transferred_at.is_some());
    assert!(owner1_history[0].tx_hash.is_some());

    Ok(())
}

#[sqlx::test]
async fn test_income_tracking_multiple_distributions(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool, "Test Asset 2").await?;

    // Create ownership records
    let owner = "0xOwner";
    create_ownership_records(&pool, asset.id, vec![(owner, 100, dec!(100.0))]).await?;

    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Record and process multiple distributions
    let distributions = vec![
        (dec!(5000.00), dec!(500.00)),  // Q1: $4,500 distributable
        (dec!(6000.00), dec!(600.00)),  // Q2: $5,400 distributable
        (dec!(7000.00), dec!(700.00)),  // Q3: $6,300 distributable
    ];

    for (i, (revenue, fees)) in distributions.iter().enumerate() {
        let request = CreateRevenueDistributionRequest {
            asset_id: asset.id,
            distribution_period: format!("2024-Q{}", i + 1),
            total_revenue: *revenue,
            total_fees: *fees,
            distribution_token: "USDC".to_string(),
        };

        let distribution = revenue_service.record_revenue(request).await?;
        revenue_service.process_distribution(distribution.id).await?;

        // Mark as completed
        let co_owner_dists = revenue_repo
            .get_co_owner_distributions(distribution.id)
            .await?;
        
        for dist in &co_owner_dists {
            revenue_repo
                .update_co_owner_distribution_status(
                    dist.id,
                    CoOwnerDistributionStatus::Completed,
                    Some(format!("tx_hash_{}", dist.id)),
                )
                .await?;
        }

        revenue_repo.mark_completed(distribution.id).await?;
    }

    // Test cumulative income
    let cumulative_income = revenue_service.get_cumulative_income(owner).await?;
    // Total: $4,500 + $5,400 + $6,300 = $16,200
    assert_eq!(cumulative_income, dec!(16200.00));

    // Test income history
    let history = revenue_service.get_income_history(owner).await?;
    assert_eq!(history.len(), 3);

    // Verify amounts (history is ordered by transferred_at DESC, so most recent first)
    let amounts: Vec<Decimal> = history.iter().map(|d| d.distribution_amount).collect();
    assert!(amounts.contains(&dec!(4500.00)));
    assert!(amounts.contains(&dec!(5400.00)));
    assert!(amounts.contains(&dec!(6300.00)));

    Ok(())
}

#[sqlx::test]
async fn test_income_tracking_multiple_assets(pool: PgPool) -> Result<(), AppError> {
    // Create multiple test assets
    let asset1 = create_test_asset(&pool, "Asset 1").await?;
    let asset2 = create_test_asset(&pool, "Asset 2").await?;
    let asset3 = create_test_asset(&pool, "Asset 3").await?;

    // Create ownership records for the same owner across multiple assets
    let owner = "0xMultiAssetOwner";
    create_ownership_records(&pool, asset1.id, vec![(owner, 50, dec!(50.0))]).await?;
    create_ownership_records(&pool, asset2.id, vec![(owner, 30, dec!(30.0))]).await?;
    create_ownership_records(&pool, asset3.id, vec![(owner, 100, dec!(100.0))]).await?;

    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Record distributions for each asset
    let asset_distributions = vec![
        (asset1.id, dec!(10000.00), dec!(1000.00)), // Asset1: $9,000 distributable, owner gets 50% = $4,500
        (asset2.id, dec!(20000.00), dec!(2000.00)), // Asset2: $18,000 distributable, owner gets 30% = $5,400
        (asset3.id, dec!(5000.00), dec!(500.00)),   // Asset3: $4,500 distributable, owner gets 100% = $4,500
    ];

    for (asset_id, revenue, fees) in asset_distributions {
        let request = CreateRevenueDistributionRequest {
            asset_id,
            distribution_period: "2024-Q1".to_string(),
            total_revenue: revenue,
            total_fees: fees,
            distribution_token: "USDC".to_string(),
        };

        let distribution = revenue_service.record_revenue(request).await?;
        revenue_service.process_distribution(distribution.id).await?;

        // Mark as completed
        let co_owner_dists = revenue_repo
            .get_co_owner_distributions(distribution.id)
            .await?;
        
        for dist in &co_owner_dists {
            revenue_repo
                .update_co_owner_distribution_status(
                    dist.id,
                    CoOwnerDistributionStatus::Completed,
                    Some(format!("tx_hash_{}", dist.id)),
                )
                .await?;
        }

        revenue_repo.mark_completed(distribution.id).await?;
    }

    // Test total cumulative income across all assets
    let total_income = revenue_service.get_cumulative_income(owner).await?;
    // Total: $4,500 + $5,400 + $4,500 = $14,400
    assert_eq!(total_income, dec!(14400.00));

    // Test income by assets
    let income_by_assets = revenue_service.get_income_by_assets(owner).await?;
    assert_eq!(income_by_assets.len(), 3);

    // Convert to map for easier testing
    let income_map: std::collections::HashMap<Uuid, Decimal> =
        income_by_assets.into_iter().collect();

    assert_eq!(income_map.get(&asset1.id), Some(&dec!(4500.00)));
    assert_eq!(income_map.get(&asset2.id), Some(&dec!(5400.00)));
    assert_eq!(income_map.get(&asset3.id), Some(&dec!(4500.00)));

    // Test asset-specific income
    let asset1_income = revenue_service.get_asset_income(owner, asset1.id).await?;
    assert_eq!(asset1_income, dec!(4500.00));

    let asset2_income = revenue_service.get_asset_income(owner, asset2.id).await?;
    assert_eq!(asset2_income, dec!(5400.00));

    let asset3_income = revenue_service.get_asset_income(owner, asset3.id).await?;
    assert_eq!(asset3_income, dec!(4500.00));

    // Test asset-specific income history
    let asset1_history = revenue_service
        .get_asset_income_history(owner, asset1.id)
        .await?;
    assert_eq!(asset1_history.len(), 1);
    assert_eq!(asset1_history[0].distribution_amount, dec!(4500.00));

    Ok(())
}

#[sqlx::test]
async fn test_income_tracking_excludes_pending_distributions(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool, "Test Asset Pending").await?;

    // Create ownership records
    let owner = "0xOwnerPending";
    create_ownership_records(&pool, asset.id, vec![(owner, 100, dec!(100.0))]).await?;

    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Record and process distribution but don't mark as completed
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: dec!(1000.00),
        distribution_token: "USDC".to_string(),
    };

    let distribution = revenue_service.record_revenue(request).await?;
    revenue_service.process_distribution(distribution.id).await?;

    // Don't mark as completed - leave in PENDING status

    // Test cumulative income - should be zero since distribution is not completed
    let income = revenue_service.get_cumulative_income(owner).await?;
    assert_eq!(income, Decimal::ZERO);

    // Test income history - should be empty
    let history = revenue_service.get_income_history(owner).await?;
    assert_eq!(history.len(), 0);

    Ok(())
}

#[sqlx::test]
async fn test_income_tracking_with_zero_income(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool, "Test Asset Zero").await?;

    // Create ownership record
    let owner = "0xOwnerZero";
    create_ownership_records(&pool, asset.id, vec![(owner, 100, dec!(100.0))]).await?;

    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo, asset_repo, ownership_repo);

    // Test cumulative income for owner with no distributions
    let income = revenue_service.get_cumulative_income(owner).await?;
    assert_eq!(income, Decimal::ZERO);

    // Test asset-specific income
    let asset_income = revenue_service.get_asset_income(owner, asset.id).await?;
    assert_eq!(asset_income, Decimal::ZERO);

    // Test income by assets - should be empty
    let income_by_assets = revenue_service.get_income_by_assets(owner).await?;
    assert_eq!(income_by_assets.len(), 0);

    // Test income history - should be empty
    let history = revenue_service.get_income_history(owner).await?;
    assert_eq!(history.len(), 0);

    Ok(())
}

#[sqlx::test]
async fn test_property_71_income_tracking_update(pool: PgPool) -> Result<(), AppError> {
    // Property 71: Income Tracking Update
    // For any revenue distribution to a user, the user's income tracking SHALL be automatically
    // updated to reflect the distribution amount and timestamp.

    // Create test asset
    let asset = create_test_asset(&pool, "Property 71 Asset").await?;

    // Create ownership records
    let owner = "0xProperty71Owner";
    create_ownership_records(&pool, asset.id, vec![(owner, 100, dec!(100.0))]).await?;

    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Record initial income
    let initial_income = revenue_service.get_cumulative_income(owner).await?;
    assert_eq!(initial_income, Decimal::ZERO);

    // Record and complete a distribution
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: dec!(1000.00),
        distribution_token: "USDC".to_string(),
    };

    let distribution = revenue_service.record_revenue(request).await?;
    revenue_service.process_distribution(distribution.id).await?;

    // Mark as completed
    let co_owner_dists = revenue_repo
        .get_co_owner_distributions(distribution.id)
        .await?;
    
    for dist in &co_owner_dists {
        revenue_repo
            .update_co_owner_distribution_status(
                dist.id,
                CoOwnerDistributionStatus::Completed,
                Some(format!("tx_hash_{}", dist.id)),
            )
            .await?;
    }

    revenue_repo.mark_completed(distribution.id).await?;

    // Verify income tracking is automatically updated
    let updated_income = revenue_service.get_cumulative_income(owner).await?;
    assert_eq!(updated_income, dec!(9000.00)); // 100% of $9,000

    // Verify timestamp is recorded
    let history = revenue_service.get_income_history(owner).await?;
    assert_eq!(history.len(), 1);
    assert!(history[0].transferred_at.is_some(), "Timestamp should be recorded");

    // Verify distribution amount is correct
    assert_eq!(history[0].distribution_amount, dec!(9000.00));

    // Add another distribution
    let request2 = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q2".to_string(),
        total_revenue: dec!(5000.00),
        total_fees: dec!(500.00),
        distribution_token: "USDC".to_string(),
    };

    let distribution2 = revenue_service.record_revenue(request2).await?;
    revenue_service.process_distribution(distribution2.id).await?;

    // Mark as completed
    let co_owner_dists2 = revenue_repo
        .get_co_owner_distributions(distribution2.id)
        .await?;
    
    for dist in &co_owner_dists2 {
        revenue_repo
            .update_co_owner_distribution_status(
                dist.id,
                CoOwnerDistributionStatus::Completed,
                Some(format!("tx_hash_{}", dist.id)),
            )
            .await?;
    }

    revenue_repo.mark_completed(distribution2.id).await?;

    // Verify cumulative income is updated
    let final_income = revenue_service.get_cumulative_income(owner).await?;
    assert_eq!(final_income, dec!(13500.00)); // $9,000 + $4,500

    // Verify history has both distributions
    let final_history = revenue_service.get_income_history(owner).await?;
    assert_eq!(final_history.len(), 2);

    Ok(())
}

#[sqlx::test]
async fn test_income_tracking_with_fractional_ownership(pool: PgPool) -> Result<(), AppError> {
    // Test income tracking with precise fractional ownership percentages
    let asset = create_test_asset(&pool, "Fractional Asset").await?;

    // Create ownership records with fractional percentages
    let owner1 = "0xOwner1";
    let owner2 = "0xOwner2";
    let owner3 = "0xOwner3";
    create_ownership_records(
        &pool,
        asset.id,
        vec![
            (owner1, 33, dec!(33.333333)),
            (owner2, 33, dec!(33.333333)),
            (owner3, 34, dec!(33.333334)),
        ],
    )
    .await?;

    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo, ownership_repo);

    // Record distribution
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: dec!(1000.00),
        distribution_token: "USDC".to_string(),
    };

    let distribution = revenue_service.record_revenue(request).await?;
    revenue_service.process_distribution(distribution.id).await?;

    // Mark as completed
    let co_owner_dists = revenue_repo
        .get_co_owner_distributions(distribution.id)
        .await?;
    
    for dist in &co_owner_dists {
        revenue_repo
            .update_co_owner_distribution_status(
                dist.id,
                CoOwnerDistributionStatus::Completed,
                Some(format!("tx_hash_{}", dist.id)),
            )
            .await?;
    }

    revenue_repo.mark_completed(distribution.id).await?;

    // Verify income for each owner
    let owner1_income = revenue_service.get_cumulative_income(owner1).await?;
    let owner2_income = revenue_service.get_cumulative_income(owner2).await?;
    let owner3_income = revenue_service.get_cumulative_income(owner3).await?;

    // Each should get approximately 1/3 of $9,000 = $3,000
    // Owner1: 33.333333% of $9,000 = $2,999.99997
    // Owner2: 33.333333% of $9,000 = $2,999.99997
    // Owner3: 33.333334% of $9,000 = $3,000.00006
    assert!(owner1_income >= dec!(2999.99) && owner1_income <= dec!(3000.01));
    assert!(owner2_income >= dec!(2999.99) && owner2_income <= dec!(3000.01));
    assert!(owner3_income >= dec!(2999.99) && owner3_income <= dec!(3000.01));

    // Total should equal distributable amount
    let total = owner1_income + owner2_income + owner3_income;
    assert!(total >= dec!(8999.99) && total <= dec!(9000.01));

    Ok(())
}

#[sqlx::test]
async fn test_income_tracking_asset_not_found(pool: PgPool) -> Result<(), AppError> {
    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo, asset_repo, ownership_repo);

    // Try to get income for non-existent asset
    let non_existent_asset_id = Uuid::new_v4();
    let result = revenue_service
        .get_asset_income("0xOwner", non_existent_asset_id)
        .await;

    // Should return NotFound error
    assert!(result.is_err());
    match result {
        Err(AppError::NotFound(msg)) => {
            assert!(msg.contains("Asset with id"));
            assert!(msg.contains("not found"));
        }
        _ => panic!("Expected NotFound error"),
    }

    Ok(())
}
