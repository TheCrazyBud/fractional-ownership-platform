use backend::error::AppError;
use backend::models::asset::{Asset, AssetType, VerificationStatus};
use backend::models::revenue::{CreateRevenueDistributionRequest, DistributionStatus, RevenueDistribution};
use backend::repositories::asset::AssetRepository;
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
    .bind(100)
    .bind(VerificationStatus::Verified.to_string())
    .bind(Utc::now())
    .bind(Utc::now())
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(asset)
}

#[sqlx::test]
async fn test_record_revenue_success(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo, asset_repo);

    // Create revenue distribution request
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: dec!(1000.00),
        distribution_token: "USDC".to_string(),
    };

    // Record revenue
    let distribution = revenue_service.record_revenue(request).await?;

    // Verify distribution was created
    assert_eq!(distribution.asset_id, asset.id);
    assert_eq!(distribution.distribution_period, "2024-Q1");
    assert_eq!(distribution.total_revenue, dec!(10000.00));
    assert_eq!(distribution.total_fees, dec!(1000.00));
    assert_eq!(distribution.distributable_amount, dec!(9000.00));
    assert_eq!(distribution.distribution_token, "USDC");
    assert!(matches!(distribution.status, DistributionStatus::Pending));

    Ok(())
}

#[sqlx::test]
async fn test_record_revenue_negative_amount(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo, asset_repo);

    // Create revenue distribution request with negative revenue
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(-100.00),
        total_fees: dec!(10.00),
        distribution_token: "USDC".to_string(),
    };

    // Attempt to record revenue
    let result = revenue_service.record_revenue(request).await;

    // Verify error
    assert!(result.is_err());
    match result {
        Err(AppError::ValidationError(msg)) => {
            assert_eq!(msg, "Revenue amount must be positive");
        }
        _ => panic!("Expected ValidationError"),
    }

    Ok(())
}

#[sqlx::test]
async fn test_record_revenue_negative_fees(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo, asset_repo);

    // Create revenue distribution request with negative fees
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(1000.00),
        total_fees: dec!(-10.00),
        distribution_token: "USDC".to_string(),
    };

    // Attempt to record revenue
    let result = revenue_service.record_revenue(request).await;

    // Verify error
    assert!(result.is_err());
    match result {
        Err(AppError::ValidationError(msg)) => {
            assert_eq!(msg, "Total fees cannot be negative");
        }
        _ => panic!("Expected ValidationError"),
    }

    Ok(())
}

#[sqlx::test]
async fn test_record_revenue_insufficient_revenue(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo, asset_repo);

    // Create revenue distribution request with insufficient revenue
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(100.00),
        total_fees: dec!(200.00),
        distribution_token: "USDC".to_string(),
    };

    // Attempt to record revenue
    let result = revenue_service.record_revenue(request).await;

    // Verify error
    assert!(result.is_err());
    match result {
        Err(AppError::ValidationError(msg)) => {
            assert_eq!(msg, "Revenue is insufficient to cover fees");
        }
        _ => panic!("Expected ValidationError"),
    }

    Ok(())
}

#[sqlx::test]
async fn test_record_revenue_empty_distribution_period(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo, asset_repo);

    // Create revenue distribution request with empty distribution period
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "".to_string(),
        total_revenue: dec!(1000.00),
        total_fees: dec!(100.00),
        distribution_token: "USDC".to_string(),
    };

    // Attempt to record revenue
    let result = revenue_service.record_revenue(request).await;

    // Verify error
    assert!(result.is_err());
    match result {
        Err(AppError::ValidationError(msg)) => {
            assert_eq!(msg, "Distribution period cannot be empty");
        }
        _ => panic!("Expected ValidationError"),
    }

    Ok(())
}

#[sqlx::test]
async fn test_record_revenue_empty_distribution_token(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo, asset_repo);

    // Create revenue distribution request with empty distribution token
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(1000.00),
        total_fees: dec!(100.00),
        distribution_token: "".to_string(),
    };

    // Attempt to record revenue
    let result = revenue_service.record_revenue(request).await;

    // Verify error
    assert!(result.is_err());
    match result {
        Err(AppError::ValidationError(msg)) => {
            assert_eq!(msg, "Distribution token cannot be empty");
        }
        _ => panic!("Expected ValidationError"),
    }

    Ok(())
}

#[sqlx::test]
async fn test_record_revenue_asset_not_found(pool: PgPool) -> Result<(), AppError> {
    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo, asset_repo);

    // Create revenue distribution request with non-existent asset
    let non_existent_asset_id = Uuid::new_v4();
    let request = CreateRevenueDistributionRequest {
        asset_id: non_existent_asset_id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(1000.00),
        total_fees: dec!(100.00),
        distribution_token: "USDC".to_string(),
    };

    // Attempt to record revenue
    let result = revenue_service.record_revenue(request).await;

    // Verify error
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

#[sqlx::test]
async fn test_record_revenue_with_zero_fees(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo, asset_repo);

    // Create revenue distribution request with zero fees
    let request = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: Decimal::ZERO,
        distribution_token: "USDC".to_string(),
    };

    // Record revenue
    let distribution = revenue_service.record_revenue(request).await?;

    // Verify distribution was created with full amount distributable
    assert_eq!(distribution.total_revenue, dec!(10000.00));
    assert_eq!(distribution.total_fees, Decimal::ZERO);
    assert_eq!(distribution.distributable_amount, dec!(10000.00));

    Ok(())
}

#[sqlx::test]
async fn test_get_asset_distributions(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo, asset_repo);

    // Record multiple revenue distributions
    for i in 1..=3 {
        let request = CreateRevenueDistributionRequest {
            asset_id: asset.id,
            distribution_period: format!("2024-Q{}", i),
            total_revenue: dec!(10000.00) * Decimal::from(i),
            total_fees: dec!(1000.00) * Decimal::from(i),
            distribution_token: "USDC".to_string(),
        };
        revenue_service.record_revenue(request).await?;
    }

    // Get all distributions for asset
    let distributions = revenue_service.get_asset_distributions(asset.id).await?;

    // Verify we got all distributions
    assert_eq!(distributions.len(), 3);

    Ok(())
}

#[sqlx::test]
async fn test_get_total_revenue(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo.clone(), asset_repo);

    // Record revenue distributions
    let request1 = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q1".to_string(),
        total_revenue: dec!(10000.00),
        total_fees: dec!(1000.00),
        distribution_token: "USDC".to_string(),
    };
    let dist1 = revenue_service.record_revenue(request1).await?;

    let request2 = CreateRevenueDistributionRequest {
        asset_id: asset.id,
        distribution_period: "2024-Q2".to_string(),
        total_revenue: dec!(15000.00),
        total_fees: dec!(1500.00),
        distribution_token: "USDC".to_string(),
    };
    let dist2 = revenue_service.record_revenue(request2).await?;

    // Mark distributions as completed
    revenue_repo.mark_completed(dist1.id).await?;
    revenue_repo.mark_completed(dist2.id).await?;

    // Get total revenue
    let total_revenue = revenue_service.get_total_revenue(asset.id).await?;

    // Verify total
    assert_eq!(total_revenue, dec!(25000.00));

    Ok(())
}

#[sqlx::test]
async fn test_calculate_distributable_amount(pool: PgPool) -> Result<(), AppError> {
    // Create test asset
    let asset = create_test_asset(&pool).await?;

    // Initialize service
    let asset_repo = AssetRepository::new(pool.clone());
    let revenue_repo = RevenueRepository::new(pool.clone());
    let revenue_service = RevenueService::new(revenue_repo, asset_repo);

    // Test various revenue and fee combinations
    let test_cases = vec![
        (dec!(10000.00), dec!(1000.00), dec!(9000.00)),
        (dec!(5000.00), dec!(500.00), dec!(4500.00)),
        (dec!(1000.00), Decimal::ZERO, dec!(1000.00)),
        (dec!(2000.00), dec!(2000.00), Decimal::ZERO),
    ];

    for (revenue, fees, expected_distributable) in test_cases {
        let request = CreateRevenueDistributionRequest {
            asset_id: asset.id,
            distribution_period: format!("2024-{}", revenue),
            total_revenue: revenue,
            total_fees: fees,
            distribution_token: "USDC".to_string(),
        };

        let distribution = revenue_service.record_revenue(request).await?;
        assert_eq!(distribution.distributable_amount, expected_distributable);
    }

    Ok(())
}
