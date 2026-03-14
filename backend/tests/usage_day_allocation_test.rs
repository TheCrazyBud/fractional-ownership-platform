// Unit tests for usage day allocation
// Requirement 7.6: Allocate annual usage days proportional to ownership percentage

use chrono::{Duration, Utc};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::PgPool;
use uuid::Uuid;

use backend::error::AppError;
use backend::models::asset::{Asset, AssetType, VerificationStatus};
use backend::models::booking::{BookingStatus, CreateBookingRequest, UsageDayAllocation};
use backend::models::ownership::OwnershipRecord;
use backend::repositories::asset::AssetRepository;
use backend::repositories::booking::BookingRepository;
use backend::repositories::ownership::OwnershipRepository;
use backend::services::booking::BookingService;

async fn setup_test_db() -> PgPool {
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost/coownership_test".to_string());
    
    PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to test database")
}

async fn create_test_asset(pool: &PgPool) -> Asset {
    let asset_repo = AssetRepository::new(pool.clone());
    
    let asset = Asset {
        id: Uuid::new_v4(),
        asset_type: AssetType::RealEstate,
        title: "Test Property".to_string(),
        description: Some("Test property for usage allocation".to_string()),
        valuation: dec!(1000000.0),
        location_country: Some("US".to_string()),
        location_state: Some("CA".to_string()),
        location_city: Some("San Francisco".to_string()),
        fraction_count: 100,
        available_fractions: 100,
        ownership_contract_address: Some("test_contract".to_string()),
        ownership_chain: Some("solana".to_string()),
        spv_entity_id: None,
        verification_status: VerificationStatus::Verified,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };
    
    sqlx::query(
        r#"
        INSERT INTO assets (
            id, asset_type, title, description, valuation,
            location_country, location_state, location_city,
            fraction_count, available_fractions,
            ownership_contract_address, ownership_chain,
            verification_status
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
        "#,
    )
    .bind(asset.id)
    .bind(&asset.asset_type)
    .bind(&asset.title)
    .bind(&asset.description)
    .bind(asset.valuation)
    .bind(&asset.location_country)
    .bind(&asset.location_state)
    .bind(&asset.location_city)
    .bind(asset.fraction_count)
    .bind(asset.available_fractions)
    .bind(&asset.ownership_contract_address)
    .bind(&asset.ownership_chain)
    .bind(&asset.verification_status)
    .execute(pool)
    .await
    .expect("Failed to create test asset");
    
    asset
}

async fn create_test_user(pool: &PgPool) -> (Uuid, String) {
    let user_id = Uuid::new_v4();
    let wallet_address = format!("wallet_{}", user_id);
    
    sqlx::query(
        r#"
        INSERT INTO users (id, email, kyc_status)
        VALUES ($1, $2, $3)
        "#,
    )
    .bind(user_id)
    .bind(format!("user_{}@test.com", user_id))
    .bind("APPROVED")
    .execute(pool)
    .await
    .expect("Failed to create test user");
    
    (user_id, wallet_address)
}

async fn create_test_ownership(
    pool: &PgPool,
    asset_id: Uuid,
    user_id: Uuid,
    wallet_address: &str,
    ownership_percentage: Decimal,
) -> OwnershipRecord {
    let ownership_repo = OwnershipRepository::new(pool.clone());
    
    let ownership = OwnershipRecord {
        id: Uuid::new_v4(),
        asset_id,
        owner_address: wallet_address.to_string(),
        fraction_count: 10,
        ownership_percentage,
        acquired_at: Utc::now(),
        updated_at: Utc::now(),
    };
    
    sqlx::query(
        r#"
        INSERT INTO ownership_records (
            id, asset_id, owner_address, fraction_count, ownership_percentage
        )
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(ownership.id)
    .bind(ownership.asset_id)
    .bind(&ownership.owner_address)
    .bind(ownership.fraction_count)
    .bind(ownership.ownership_percentage)
    .execute(pool)
    .await
    .expect("Failed to create test ownership");
    
    ownership
}

#[tokio::test]
async fn test_allocation_calculation_proportional_to_ownership() {
    // Property 37: Usage Day Allocation
    // For any co-owner, allocated annual usage days SHALL be proportional to ownership percentage
    
    let pool = setup_test_db().await;
    let booking_repo = BookingRepository::new(pool.clone());
    
    let asset = create_test_asset(&pool).await;
    let (user_id, wallet_address) = create_test_user(&pool).await;
    let ownership_percentage = dec!(10.0); // 10% ownership
    create_test_ownership(&pool, asset.id, user_id, &wallet_address, ownership_percentage).await;
    
    let year = Utc::now().year();
    let annual_usage_days = 365;
    
    // Get or create allocation
    let allocation = booking_repo
        .get_or_create_allocation(
            asset.id,
            user_id,
            &wallet_address,
            year,
            ownership_percentage,
            annual_usage_days,
        )
        .await
        .expect("Failed to create allocation");
    
    // Verify allocation is proportional: 10% of 365 days = 36.5 days
    let expected_days = dec!(36.5);
    assert_eq!(
        allocation.total_days_allocated, expected_days,
        "Allocation should be proportional to ownership percentage"
    );
    assert_eq!(
        allocation.days_available, expected_days,
        "Initially all days should be available"
    );
    assert_eq!(
        allocation.days_used, dec!(0.0),
        "Initially no days should be used"
    );
}

#[tokio::test]
async fn test_booking_enforces_allocation_limits() {
    // Property 37: Usage Day Allocation - Enforce allocation limits
    
    let pool = setup_test_db().await;
    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    
    let booking_service = BookingService::new(booking_repo, ownership_repo, asset_repo);
    
    let asset = create_test_asset(&pool).await;
    let (user_id, wallet_address) = create_test_user(&pool).await;
    let ownership_percentage = dec!(10.0); // 10% = 36.5 days per year
    create_test_ownership(&pool, asset.id, user_id, &wallet_address, ownership_percentage).await;
    
    // Try to book 40 days (more than allocated 36.5 days)
    let start_time = Utc::now() + Duration::days(10);
    let end_time = start_time + Duration::days(40); // 40 days
    
    let request = CreateBookingRequest {
        asset_id: asset.id,
        start_time,
        end_time,
    };
    
    let result = booking_service
        .create_booking(user_id, &wallet_address, request)
        .await;
    
    // Should fail due to insufficient allocation
    assert!(result.is_err(), "Booking should fail when exceeding allocation");
    
    if let Err(AppError::ValidationError(msg)) = result {
        assert!(
            msg.contains("Insufficient usage days available"),
            "Error should mention insufficient days: {}",
            msg
        );
    } else {
        panic!("Expected ValidationError for insufficient allocation");
    }
}

#[tokio::test]
async fn test_booking_deducts_from_allocation() {
    // Property 37: Track used vs available days
    
    let pool = setup_test_db().await;
    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    
    let booking_service = BookingService::new(booking_repo.clone(), ownership_repo, asset_repo);
    
    let asset = create_test_asset(&pool).await;
    let (user_id, wallet_address) = create_test_user(&pool).await;
    let ownership_percentage = dec!(10.0); // 10% = 36.5 days per year
    create_test_ownership(&pool, asset.id, user_id, &wallet_address, ownership_percentage).await;
    
    // Book 5 days
    let start_time = Utc::now() + Duration::days(10);
    let end_time = start_time + Duration::days(5);
    
    let request = CreateBookingRequest {
        asset_id: asset.id,
        start_time,
        end_time,
    };
    
    let response = booking_service
        .create_booking(user_id, &wallet_address, request)
        .await
        .expect("Booking should succeed");
    
    // Get allocation to verify days were deducted
    let year = start_time.year();
    let allocation = booking_repo
        .get_user_allocation(asset.id, user_id, year)
        .await
        .expect("Failed to get allocation")
        .expect("Allocation should exist");
    
    assert_eq!(
        allocation.days_used, dec!(5.0),
        "5 days should be marked as used"
    );
    assert_eq!(
        allocation.days_available, dec!(31.5),
        "Available days should be reduced (36.5 - 5 = 31.5)"
    );
}

#[tokio::test]
async fn test_cancellation_releases_allocation() {
    // Property 37: Track used vs available days - cancellation releases days
    
    let pool = setup_test_db().await;
    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    
    let booking_service = BookingService::new(booking_repo.clone(), ownership_repo, asset_repo);
    
    let asset = create_test_asset(&pool).await;
    let (user_id, wallet_address) = create_test_user(&pool).await;
    let ownership_percentage = dec!(10.0);
    create_test_ownership(&pool, asset.id, user_id, &wallet_address, ownership_percentage).await;
    
    // Book 5 days far in the future (so cancellation is allowed)
    let start_time = Utc::now() + Duration::days(30);
    let end_time = start_time + Duration::days(5);
    
    let request = CreateBookingRequest {
        asset_id: asset.id,
        start_time,
        end_time,
    };
    
    let response = booking_service
        .create_booking(user_id, &wallet_address, request)
        .await
        .expect("Booking should succeed");
    
    let booking_id = response.booking.id;
    
    // Verify days were deducted
    let year = start_time.year();
    let allocation_before = booking_repo
        .get_user_allocation(asset.id, user_id, year)
        .await
        .expect("Failed to get allocation")
        .expect("Allocation should exist");
    
    assert_eq!(allocation_before.days_used, dec!(5.0));
    assert_eq!(allocation_before.days_available, dec!(31.5));
    
    // Cancel the booking
    let cancel_response = booking_service
        .cancel_booking(booking_id, user_id, Some("Test cancellation".to_string()))
        .await
        .expect("Cancellation should succeed");
    
    assert_eq!(cancel_response.booking.status, BookingStatus::Cancelled);
    
    // Verify days were released back
    let allocation_after = booking_repo
        .get_user_allocation(asset.id, user_id, year)
        .await
        .expect("Failed to get allocation")
        .expect("Allocation should exist");
    
    assert_eq!(
        allocation_after.days_used, dec!(0.0),
        "Days should be released after cancellation"
    );
    assert_eq!(
        allocation_after.days_available, dec!(36.5),
        "All days should be available again"
    );
}

#[tokio::test]
async fn test_multiple_bookings_track_cumulative_usage() {
    // Property 37: Track used vs available days - cumulative tracking
    
    let pool = setup_test_db().await;
    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    
    let booking_service = BookingService::new(booking_repo.clone(), ownership_repo, asset_repo);
    
    let asset = create_test_asset(&pool).await;
    let (user_id, wallet_address) = create_test_user(&pool).await;
    let ownership_percentage = dec!(10.0); // 36.5 days
    create_test_ownership(&pool, asset.id, user_id, &wallet_address, ownership_percentage).await;
    
    // Book 3 separate periods
    let bookings = vec![
        (10, 3),  // 3 days, starting in 10 days
        (20, 5),  // 5 days, starting in 20 days
        (30, 7),  // 7 days, starting in 30 days
    ];
    
    for (start_offset, duration) in bookings {
        let start_time = Utc::now() + Duration::days(start_offset);
        let end_time = start_time + Duration::days(duration);
        
        let request = CreateBookingRequest {
            asset_id: asset.id,
            start_time,
            end_time,
        };
        
        booking_service
            .create_booking(user_id, &wallet_address, request)
            .await
            .expect("Booking should succeed");
    }
    
    // Verify cumulative usage
    let year = Utc::now().year();
    let allocation = booking_repo
        .get_user_allocation(asset.id, user_id, year)
        .await
        .expect("Failed to get allocation")
        .expect("Allocation should exist");
    
    assert_eq!(
        allocation.days_used, dec!(15.0),
        "Total days used should be 3 + 5 + 7 = 15"
    );
    assert_eq!(
        allocation.days_available, dec!(21.5),
        "Available days should be 36.5 - 15 = 21.5"
    );
}

#[tokio::test]
async fn test_different_ownership_percentages_get_proportional_allocations() {
    // Property 37: Proportional allocation for different ownership levels
    
    let pool = setup_test_db().await;
    let booking_repo = BookingRepository::new(pool.clone());
    
    let asset = create_test_asset(&pool).await;
    let year = Utc::now().year();
    let annual_usage_days = 365;
    
    // Create users with different ownership percentages
    let test_cases = vec![
        (dec!(5.0), dec!(18.25)),   // 5% = 18.25 days
        (dec!(10.0), dec!(36.5)),   // 10% = 36.5 days
        (dec!(25.0), dec!(91.25)),  // 25% = 91.25 days
        (dec!(50.0), dec!(182.5)),  // 50% = 182.5 days
    ];
    
    for (ownership_pct, expected_days) in test_cases {
        let (user_id, wallet_address) = create_test_user(&pool).await;
        create_test_ownership(&pool, asset.id, user_id, &wallet_address, ownership_pct).await;
        
        let allocation = booking_repo
            .get_or_create_allocation(
                asset.id,
                user_id,
                &wallet_address,
                year,
                ownership_pct,
                annual_usage_days,
            )
            .await
            .expect("Failed to create allocation");
        
        assert_eq!(
            allocation.total_days_allocated, expected_days,
            "{}% ownership should get {} days",
            ownership_pct, expected_days
        );
    }
}

#[tokio::test]
async fn test_allocation_summary_shows_all_coowners() {
    // Property 37: Track allocations for all co-owners
    
    let pool = setup_test_db().await;
    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    
    let booking_service = BookingService::new(booking_repo.clone(), ownership_repo, asset_repo);
    
    let asset = create_test_asset(&pool).await;
    let year = Utc::now().year();
    
    // Create 3 co-owners with different ownership percentages
    let coowners = vec![
        (dec!(10.0), "owner1"),
        (dec!(15.0), "owner2"),
        (dec!(20.0), "owner3"),
    ];
    
    for (ownership_pct, name) in &coowners {
        let (user_id, wallet_address) = create_test_user(&pool).await;
        create_test_ownership(&pool, asset.id, user_id, &wallet_address, *ownership_pct).await;
        
        // Create allocation by making a booking request (which creates allocation)
        booking_repo
            .get_or_create_allocation(
                asset.id,
                user_id,
                &wallet_address,
                year,
                *ownership_pct,
                365,
            )
            .await
            .expect("Failed to create allocation");
    }
    
    // Get allocation summary
    let summary = booking_service
        .get_allocation_summary(asset.id, year)
        .await
        .expect("Failed to get summary");
    
    assert_eq!(
        summary.allocations.len(), 3,
        "Summary should show all 3 co-owners"
    );
    assert_eq!(summary.total_annual_days, 365);
    assert_eq!(summary.year, year);
}

#[tokio::test]
async fn test_partial_day_booking_rounds_up() {
    // Property 37: Partial days round up to full days
    
    let pool = setup_test_db().await;
    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    
    let booking_service = BookingService::new(booking_repo.clone(), ownership_repo, asset_repo);
    
    let asset = create_test_asset(&pool).await;
    let (user_id, wallet_address) = create_test_user(&pool).await;
    let ownership_percentage = dec!(10.0);
    create_test_ownership(&pool, asset.id, user_id, &wallet_address, ownership_percentage).await;
    
    // Book 12 hours (0.5 days, should round up to 1 day)
    let start_time = Utc::now() + Duration::days(10);
    let end_time = start_time + Duration::hours(12);
    
    let request = CreateBookingRequest {
        asset_id: asset.id,
        start_time,
        end_time,
    };
    
    booking_service
        .create_booking(user_id, &wallet_address, request)
        .await
        .expect("Booking should succeed");
    
    // Verify 1 full day was deducted
    let year = start_time.year();
    let allocation = booking_repo
        .get_user_allocation(asset.id, user_id, year)
        .await
        .expect("Failed to get allocation")
        .expect("Allocation should exist");
    
    assert_eq!(
        allocation.days_used, dec!(1.0),
        "Partial day should round up to 1 full day"
    );
}

