use backend::error::AppError;
use backend::models::booking::{BookingStatus, CreateBookingRequest, UsageBooking};
use backend::repositories::asset::AssetRepository;
use backend::repositories::booking::BookingRepository;
use backend::repositories::ownership::OwnershipRepository;
use backend::services::booking::BookingService;
use chrono::{Duration, Utc};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::PgPool;
use uuid::Uuid;

/// Helper function to create test database pool
async fn create_test_pool() -> PgPool {
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost/coownership_test".to_string());

    PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to test database")
}

/// Helper function to create a test asset
async fn create_test_asset(pool: &PgPool) -> Uuid {
    let asset_id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO assets (
            id, asset_type, title, description, valuation,
            fraction_count, available_fractions, verification_status,
            listing_fee_paid, published, created_at, updated_at
        )
        VALUES ($1, 'REAL_ESTATE', 'Test Property', 'A test property', 1000000,
                100, 100, 'VERIFIED', true, true, NOW(), NOW())
        "#,
    )
    .bind(asset_id)
    .execute(pool)
    .await
    .expect("Failed to create test asset");

    asset_id
}

/// Helper function to create a test user
async fn create_test_user(pool: &PgPool) -> Uuid {
    let user_id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO users (id, email, kyc_status, created_at, updated_at)
        VALUES ($1, 'test@example.com', 'APPROVED', NOW(), NOW())
        "#,
    )
    .bind(user_id)
    .execute(pool)
    .await
    .expect("Failed to create test user");

    user_id
}

/// Helper function to create ownership record
async fn create_ownership_record(
    pool: &PgPool,
    asset_id: Uuid,
    owner_address: &str,
    ownership_percentage: Decimal,
) {
    sqlx::query(
        r#"
        INSERT INTO ownership_records (
            asset_id, owner_address, fraction_count, ownership_percentage,
            acquired_at, updated_at
        )
        VALUES ($1, $2, $3, $4, NOW(), NOW())
        "#,
    )
    .bind(asset_id)
    .bind(owner_address)
    .bind((ownership_percentage * dec!(100)).to_i32().unwrap_or(0))
    .bind(ownership_percentage)
    .execute(pool)
    .await
    .expect("Failed to create ownership record");
}

/// Helper function to clean up test data
async fn cleanup_test_data(pool: &PgPool, asset_id: Uuid, user_id: Uuid) {
    let _ = sqlx::query("DELETE FROM usage_bookings WHERE asset_id = $1")
        .bind(asset_id)
        .execute(pool)
        .await;

    let _ = sqlx::query("DELETE FROM ownership_records WHERE asset_id = $1")
        .bind(asset_id)
        .execute(pool)
        .await;

    let _ = sqlx::query("DELETE FROM assets WHERE id = $1")
        .bind(asset_id)
        .execute(pool)
        .await;

    let _ = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(pool)
        .await;
}

#[tokio::test]
async fn test_create_booking_success() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;
    let user_id = create_test_user(&pool).await;
    let owner_address = "test_owner_address";

    // Create ownership record with sufficient percentage (10%)
    create_ownership_record(&pool, asset_id, owner_address, dec!(10.0)).await;

    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let booking_service = BookingService::new(booking_repo, ownership_repo, asset_repo);

    let start_time = Utc::now() + Duration::days(7);
    let end_time = start_time + Duration::days(2);

    let request = CreateBookingRequest {
        asset_id,
        start_time,
        end_time,
    };

    let result = booking_service
        .create_booking(user_id, owner_address, request)
        .await;

    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.booking.asset_id, asset_id);
    assert_eq!(response.booking.user_id, user_id);
    assert_eq!(response.booking.status, BookingStatus::Confirmed);
    assert_eq!(response.booking.ownership_percentage, dec!(10.0));

    cleanup_test_data(&pool, asset_id, user_id).await;
}

#[tokio::test]
async fn test_create_booking_insufficient_ownership() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;
    let user_id = create_test_user(&pool).await;
    let owner_address = "test_owner_address";

    // Create ownership record with insufficient percentage (3%)
    create_ownership_record(&pool, asset_id, owner_address, dec!(3.0)).await;

    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let booking_service = BookingService::new(booking_repo, ownership_repo, asset_repo);

    let start_time = Utc::now() + Duration::days(7);
    let end_time = start_time + Duration::days(2);

    let request = CreateBookingRequest {
        asset_id,
        start_time,
        end_time,
    };

    let result = booking_service
        .create_booking(user_id, owner_address, request)
        .await;

    assert!(result.is_err());
    match result.unwrap_err() {
        AppError::ValidationError(msg) => {
            assert!(msg.contains("below minimum threshold"));
        }
        _ => panic!("Expected ValidationError"),
    }

    cleanup_test_data(&pool, asset_id, user_id).await;
}

#[tokio::test]
async fn test_create_booking_scheduling_conflict() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;
    let user_id = create_test_user(&pool).await;
    let owner_address = "test_owner_address";

    // Create ownership record with sufficient percentage
    create_ownership_record(&pool, asset_id, owner_address, dec!(10.0)).await;

    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let booking_service = BookingService::new(booking_repo, ownership_repo, asset_repo);

    let start_time = Utc::now() + Duration::days(7);
    let end_time = start_time + Duration::days(2);

    // Create first booking
    let request1 = CreateBookingRequest {
        asset_id,
        start_time,
        end_time,
    };

    let result1 = booking_service
        .create_booking(user_id, owner_address, request1)
        .await;
    assert!(result1.is_ok());

    // Try to create overlapping booking
    let overlapping_start = start_time + Duration::days(1);
    let overlapping_end = end_time + Duration::days(1);

    let request2 = CreateBookingRequest {
        asset_id,
        start_time: overlapping_start,
        end_time: overlapping_end,
    };

    let result2 = booking_service
        .create_booking(user_id, owner_address, request2)
        .await;

    assert!(result2.is_err());
    match result2.unwrap_err() {
        AppError::ConflictError(msg) => {
            assert!(msg.contains("Scheduling conflict"));
        }
        _ => panic!("Expected ConflictError"),
    }

    cleanup_test_data(&pool, asset_id, user_id).await;
}

#[tokio::test]
async fn test_create_booking_invalid_time_range() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;
    let user_id = create_test_user(&pool).await;
    let owner_address = "test_owner_address";

    create_ownership_record(&pool, asset_id, owner_address, dec!(10.0)).await;

    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let booking_service = BookingService::new(booking_repo, ownership_repo, asset_repo);

    // Test with start_time >= end_time
    let start_time = Utc::now() + Duration::days(7);
    let end_time = start_time; // Same as start time

    let request = CreateBookingRequest {
        asset_id,
        start_time,
        end_time,
    };

    let result = booking_service
        .create_booking(user_id, owner_address, request)
        .await;

    assert!(result.is_err());
    match result.unwrap_err() {
        AppError::ValidationError(msg) => {
            assert!(msg.contains("Start time must be before end time"));
        }
        _ => panic!("Expected ValidationError"),
    }

    cleanup_test_data(&pool, asset_id, user_id).await;
}

#[tokio::test]
async fn test_create_booking_past_start_time() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;
    let user_id = create_test_user(&pool).await;
    let owner_address = "test_owner_address";

    create_ownership_record(&pool, asset_id, owner_address, dec!(10.0)).await;

    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let booking_service = BookingService::new(booking_repo, ownership_repo, asset_repo);

    // Test with start_time in the past
    let start_time = Utc::now() - Duration::days(1);
    let end_time = Utc::now() + Duration::days(1);

    let request = CreateBookingRequest {
        asset_id,
        start_time,
        end_time,
    };

    let result = booking_service
        .create_booking(user_id, owner_address, request)
        .await;

    assert!(result.is_err());
    match result.unwrap_err() {
        AppError::ValidationError(msg) => {
            assert!(msg.contains("Start time must be in the future"));
        }
        _ => panic!("Expected ValidationError"),
    }

    cleanup_test_data(&pool, asset_id, user_id).await;
}

#[tokio::test]
async fn test_cancel_booking_success() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;
    let user_id = create_test_user(&pool).await;
    let owner_address = "test_owner_address";

    create_ownership_record(&pool, asset_id, owner_address, dec!(10.0)).await;

    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let booking_service = BookingService::new(booking_repo, ownership_repo, asset_repo);

    // Create booking far in the future (can be cancelled)
    let start_time = Utc::now() + Duration::days(30);
    let end_time = start_time + Duration::days(2);

    let request = CreateBookingRequest {
        asset_id,
        start_time,
        end_time,
    };

    let create_result = booking_service
        .create_booking(user_id, owner_address, request)
        .await;
    assert!(create_result.is_ok());

    let booking_id = create_result.unwrap().booking.id;

    // Cancel the booking
    let cancel_result = booking_service
        .cancel_booking(booking_id, user_id, Some("Changed plans".to_string()))
        .await;

    assert!(cancel_result.is_ok());
    let response = cancel_result.unwrap();
    assert_eq!(response.booking.status, BookingStatus::Cancelled);
    assert!(response.booking.cancelled_at.is_some());
    assert_eq!(
        response.booking.cancellation_reason,
        Some("Changed plans".to_string())
    );

    cleanup_test_data(&pool, asset_id, user_id).await;
}

#[tokio::test]
async fn test_cancel_booking_unauthorized() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;
    let user_id = create_test_user(&pool).await;
    let other_user_id = Uuid::new_v4();
    let owner_address = "test_owner_address";

    create_ownership_record(&pool, asset_id, owner_address, dec!(10.0)).await;

    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let booking_service = BookingService::new(booking_repo, ownership_repo, asset_repo);

    // Create booking
    let start_time = Utc::now() + Duration::days(30);
    let end_time = start_time + Duration::days(2);

    let request = CreateBookingRequest {
        asset_id,
        start_time,
        end_time,
    };

    let create_result = booking_service
        .create_booking(user_id, owner_address, request)
        .await;
    assert!(create_result.is_ok());

    let booking_id = create_result.unwrap().booking.id;

    // Try to cancel with different user
    let cancel_result = booking_service
        .cancel_booking(booking_id, other_user_id, None)
        .await;

    assert!(cancel_result.is_err());
    match cancel_result.unwrap_err() {
        AppError::Unauthorized(msg) => {
            assert!(msg.contains("You can only cancel your own bookings"));
        }
        _ => panic!("Expected Unauthorized error"),
    }

    cleanup_test_data(&pool, asset_id, user_id).await;
}

#[tokio::test]
async fn test_get_bookings_by_asset() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;
    let user_id = create_test_user(&pool).await;
    let owner_address = "test_owner_address";

    create_ownership_record(&pool, asset_id, owner_address, dec!(10.0)).await;

    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let booking_service = BookingService::new(booking_repo, ownership_repo, asset_repo);

    // Create multiple bookings
    for i in 0..3 {
        let start_time = Utc::now() + Duration::days(7 + i * 7);
        let end_time = start_time + Duration::days(2);

        let request = CreateBookingRequest {
            asset_id,
            start_time,
            end_time,
        };

        let _ = booking_service
            .create_booking(user_id, owner_address, request)
            .await;
    }

    // Get all bookings for asset
    let result = booking_service.get_bookings_by_asset(asset_id).await;
    assert!(result.is_ok());
    let bookings = result.unwrap();
    assert_eq!(bookings.len(), 3);

    cleanup_test_data(&pool, asset_id, user_id).await;
}

#[tokio::test]
async fn test_get_upcoming_bookings() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;
    let user_id = create_test_user(&pool).await;
    let owner_address = "test_owner_address";

    create_ownership_record(&pool, asset_id, owner_address, dec!(10.0)).await;

    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let booking_service = BookingService::new(booking_repo, ownership_repo, asset_repo);

    // Create bookings in the future
    for i in 0..5 {
        let start_time = Utc::now() + Duration::days(7 + i * 7);
        let end_time = start_time + Duration::days(2);

        let request = CreateBookingRequest {
            asset_id,
            start_time,
            end_time,
        };

        let _ = booking_service
            .create_booking(user_id, owner_address, request)
            .await;
    }

    // Get upcoming bookings (limit 3)
    let result = booking_service.get_upcoming_bookings(asset_id, 3).await;
    assert!(result.is_ok());
    let bookings = result.unwrap();
    assert_eq!(bookings.len(), 3);

    // Verify they are sorted by start_time
    for i in 1..bookings.len() {
        assert!(bookings[i].start_time > bookings[i - 1].start_time);
    }

    cleanup_test_data(&pool, asset_id, user_id).await;
}

#[tokio::test]
async fn test_cancel_booking_past_deadline() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;
    let user_id = create_test_user(&pool).await;
    let owner_address = "test_owner_address";

    create_ownership_record(&pool, asset_id, owner_address, dec!(10.0)).await;

    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let booking_service = BookingService::new(booking_repo, ownership_repo, asset_repo);

    // Create booking close to start time (within 24 hours)
    // This will be past the cancellation deadline
    let start_time = Utc::now() + Duration::hours(12);
    let end_time = start_time + Duration::days(2);

    let request = CreateBookingRequest {
        asset_id,
        start_time,
        end_time,
    };

    let create_result = booking_service
        .create_booking(user_id, owner_address, request)
        .await;
    assert!(create_result.is_ok());

    let booking_id = create_result.unwrap().booking.id;

    // Try to cancel the booking (should fail - past deadline)
    let cancel_result = booking_service
        .cancel_booking(booking_id, user_id, Some("Emergency".to_string()))
        .await;

    assert!(cancel_result.is_err());
    match cancel_result.unwrap_err() {
        AppError::ValidationError(msg) => {
            assert!(msg.contains("cannot be cancelled"));
        }
        _ => panic!("Expected ValidationError"),
    }

    cleanup_test_data(&pool, asset_id, user_id).await;
}

#[tokio::test]
async fn test_cancel_booking_releases_usage_days() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;
    let user_id = create_test_user(&pool).await;
    let owner_address = "test_owner_address";

    create_ownership_record(&pool, asset_id, owner_address, dec!(10.0)).await;

    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let booking_service = BookingService::new(booking_repo, ownership_repo, asset_repo);

    // Create booking
    let start_time = Utc::now() + Duration::days(30);
    let end_time = start_time + Duration::days(3); // 3 days

    let request = CreateBookingRequest {
        asset_id,
        start_time,
        end_time,
    };

    let create_result = booking_service
        .create_booking(user_id, owner_address, request)
        .await;
    assert!(create_result.is_ok());

    let booking_id = create_result.unwrap().booking.id;

    // Get allocation before cancellation
    let year = start_time.year();
    let allocation_before = booking_repo
        .get_user_allocation(asset_id, user_id, year)
        .await
        .unwrap()
        .unwrap();

    let days_used_before = allocation_before.days_used;
    let days_available_before = allocation_before.days_available;

    // Cancel the booking
    let cancel_result = booking_service
        .cancel_booking(booking_id, user_id, None)
        .await;

    assert!(cancel_result.is_ok());
    let response = cancel_result.unwrap();
    assert_eq!(response.days_released, dec!(3.0));

    // Get allocation after cancellation
    let allocation_after = booking_repo
        .get_user_allocation(asset_id, user_id, year)
        .await
        .unwrap()
        .unwrap();

    // Verify days were released
    assert_eq!(
        allocation_after.days_used,
        days_used_before - dec!(3.0)
    );
    assert_eq!(
        allocation_after.days_available,
        days_available_before + dec!(3.0)
    );

    cleanup_test_data(&pool, asset_id, user_id).await;
}

#[tokio::test]
async fn test_cancel_booking_refund_eligible() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;
    let user_id = create_test_user(&pool).await;
    let owner_address = "test_owner_address";

    create_ownership_record(&pool, asset_id, owner_address, dec!(10.0)).await;

    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let booking_service = BookingService::new(booking_repo, ownership_repo, asset_repo);

    // Create booking far in future (within cancellation window)
    let start_time = Utc::now() + Duration::days(30);
    let end_time = start_time + Duration::days(2);

    let request = CreateBookingRequest {
        asset_id,
        start_time,
        end_time,
    };

    let create_result = booking_service
        .create_booking(user_id, owner_address, request)
        .await;
    assert!(create_result.is_ok());

    let booking_id = create_result.unwrap().booking.id;

    // Cancel the booking
    let cancel_result = booking_service
        .cancel_booking(booking_id, user_id, Some("Plans changed".to_string()))
        .await;

    assert!(cancel_result.is_ok());
    let response = cancel_result.unwrap();
    
    // Should be eligible for refund (within cancellation window)
    assert!(response.refund_eligible);
    assert!(response.refund_amount.is_some());
    assert!(response.message.contains("Refund"));

    cleanup_test_data(&pool, asset_id, user_id).await;
}

#[tokio::test]
async fn test_cancel_already_cancelled_booking() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;
    let user_id = create_test_user(&pool).await;
    let owner_address = "test_owner_address";

    create_ownership_record(&pool, asset_id, owner_address, dec!(10.0)).await;

    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let booking_service = BookingService::new(booking_repo, ownership_repo, asset_repo);

    // Create booking
    let start_time = Utc::now() + Duration::days(30);
    let end_time = start_time + Duration::days(2);

    let request = CreateBookingRequest {
        asset_id,
        start_time,
        end_time,
    };

    let create_result = booking_service
        .create_booking(user_id, owner_address, request)
        .await;
    assert!(create_result.is_ok());

    let booking_id = create_result.unwrap().booking.id;

    // Cancel the booking first time
    let cancel_result1 = booking_service
        .cancel_booking(booking_id, user_id, None)
        .await;
    assert!(cancel_result1.is_ok());

    // Try to cancel again (should fail)
    let cancel_result2 = booking_service
        .cancel_booking(booking_id, user_id, None)
        .await;

    assert!(cancel_result2.is_err());
    match cancel_result2.unwrap_err() {
        AppError::ValidationError(msg) => {
            assert!(msg.contains("cannot be cancelled"));
        }
        _ => panic!("Expected ValidationError"),
    }

    cleanup_test_data(&pool, asset_id, user_id).await;
}

#[tokio::test]
async fn test_cancelled_booking_releases_time_slot() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;
    let user_id = create_test_user(&pool).await;
    let owner_address = "test_owner_address";

    create_ownership_record(&pool, asset_id, owner_address, dec!(10.0)).await;

    let booking_repo = BookingRepository::new(pool.clone());
    let ownership_repo = OwnershipRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let booking_service = BookingService::new(booking_repo, ownership_repo, asset_repo);

    // Create booking
    let start_time = Utc::now() + Duration::days(30);
    let end_time = start_time + Duration::days(2);

    let request = CreateBookingRequest {
        asset_id,
        start_time,
        end_time,
    };

    let create_result = booking_service
        .create_booking(user_id, owner_address, request.clone())
        .await;
    assert!(create_result.is_ok());

    let booking_id = create_result.unwrap().booking.id;

    // Verify conflict exists
    let conflicts_before = booking_service
        .check_conflicts(asset_id, start_time, end_time)
        .await
        .unwrap();
    assert_eq!(conflicts_before.len(), 1);

    // Cancel the booking
    let cancel_result = booking_service
        .cancel_booking(booking_id, user_id, None)
        .await;
    assert!(cancel_result.is_ok());

    // Verify time slot is now available (no conflicts with cancelled bookings)
    let conflicts_after = booking_service
        .check_conflicts(asset_id, start_time, end_time)
        .await
        .unwrap();
    assert_eq!(conflicts_after.len(), 0);

    // Should be able to create a new booking in the same time slot
    let new_request = CreateBookingRequest {
        asset_id,
        start_time,
        end_time,
    };

    let new_result = booking_service
        .create_booking(user_id, owner_address, new_request)
        .await;
    assert!(new_result.is_ok());

    cleanup_test_data(&pool, asset_id, user_id).await;
}
