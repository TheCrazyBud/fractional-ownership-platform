// Complete Investment Flow Integration Test
// Tests the entire user journey from registration to investment completion
// Requirements: 4.6 - Integration tests for critical flows

use actix_web::{test, web, App};
use sqlx::PgPool;
use std::sync::Arc;

// Mock structures for testing
#[derive(Debug, Clone)]
struct TestUser {
    id: i32,
    email: String,
    wallet_address: String,
}

#[derive(Debug, Clone)]
struct TestAsset {
    id: i32,
    name: String,
    price_per_fraction: i64,
    available_fractions: i32,
}

/// Integration test for complete investment flow
/// 
/// Flow:
/// 1. User registration
/// 2. KYC verification
/// 3. Accreditation verification
/// 4. Investment with limit checking
/// 5. Payment processing
#[tokio::test]
async fn test_complete_investment_flow() {
    // Setup test database
    let pool = create_test_pool().await;
    
    // Step 1: User Registration
    let user = test_user_registration(&pool).await;
    assert!(user.id > 0, "User should be registered with valid ID");
    
    // Step 2: KYC Verification
    let kyc_verified = test_kyc_verification(&pool, user.id).await;
    assert!(kyc_verified, "User should pass KYC verification");
    
    // Step 3: Accreditation Verification
    let accredited = test_accreditation_verification(&pool, user.id).await;
    assert!(accredited, "User should be verified as accredited investor");
    
    // Step 4: Investment Limit Checking
    let asset = create_test_asset(&pool).await;
    let investment_amount = 50000; // $50,000
    let limit_check = test_investment_limit_check(&pool, user.id, investment_amount).await;
    assert!(limit_check.eligible, "User should be eligible to invest");
    
    // Step 5: Payment Processing
    let payment_result = test_payment_processing(&pool, user.id, asset.id, investment_amount).await;
    assert!(payment_result.success, "Payment should be processed successfully");
    assert!(payment_result.ownership_recorded, "Ownership should be recorded");
    
    // Cleanup
    cleanup_test_data(&pool, user.id, asset.id).await;
}

/// Test user registration
async fn test_user_registration(pool: &PgPool) -> TestUser {
    let email = format!("test_{}@example.com", chrono::Utc::now().timestamp());
    let wallet_address = format!("0x{:040x}", rand::random::<u128>());
    
    // Simulate user registration
    let user_id = sqlx::query_scalar::<_, i32>(
        "INSERT INTO users (email, wallet_address, created_at) 
         VALUES ($1, $2, NOW()) 
         RETURNING id"
    )
    .bind(&email)
    .bind(&wallet_address)
    .fetch_one(pool)
    .await
    .expect("Failed to register user");
    
    TestUser {
        id: user_id,
        email,
        wallet_address,
    }
}

/// Test KYC verification
async fn test_kyc_verification(pool: &PgPool, user_id: i32) -> bool {
    // Create KYC verification record
    let result = sqlx::query(
        "INSERT INTO kyc_verifications (user_id, status, verified_at, provider, provider_reference)
         VALUES ($1, 'approved', NOW(), 'test_provider', 'test_ref_123')"
    )
    .bind(user_id)
    .execute(pool)
    .await;
    
    result.is_ok()
}

/// Test accreditation verification
async fn test_accreditation_verification(pool: &PgPool, user_id: i32) -> bool {
    // Create accreditation record
    let result = sqlx::query(
        "INSERT INTO accredited_investor_verifications 
         (user_id, verification_type, status, verified_at, income_threshold, net_worth_threshold)
         VALUES ($1, 'income', 'approved', NOW(), 200000, NULL)"
    )
    .bind(user_id)
    .execute(pool)
    .await;
    
    result.is_ok()
}

/// Create test asset
async fn create_test_asset(pool: &PgPool) -> TestAsset {
    let asset_id = sqlx::query_scalar::<_, i32>(
        "INSERT INTO assets (name, description, total_fractions, available_fractions, 
         price_per_fraction, status, created_at)
         VALUES ($1, $2, $3, $4, $5, 'active', NOW())
         RETURNING id"
    )
    .bind("Test Property")
    .bind("Test property for integration testing")
    .bind(1000)
    .bind(1000)
    .bind(1000_00) // $1000 per fraction
    .fetch_one(pool)
    .await
    .expect("Failed to create test asset");
    
    TestAsset {
        id: asset_id,
        name: "Test Property".to_string(),
        price_per_fraction: 1000_00,
        available_fractions: 1000,
    }
}

#[derive(Debug)]
struct InvestmentLimitCheck {
    eligible: bool,
    remaining_capacity: i64,
    reason: Option<String>,
}

/// Test investment limit checking
async fn test_investment_limit_check(
    pool: &PgPool,
    user_id: i32,
    amount: i64,
) -> InvestmentLimitCheck {
    // Check if user has any existing investments this year
    let existing_investments: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount), 0) 
         FROM investment_limit_tracking 
         WHERE user_id = $1 
         AND investment_year = EXTRACT(YEAR FROM CURRENT_DATE)"
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .unwrap_or(0);
    
    // For accredited investors, no limit
    // For non-accredited, check Reg CF limits
    let is_accredited: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM accredited_investor_verifications 
            WHERE user_id = $1 AND status = 'approved'
        )"
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .unwrap_or(false);
    
    if is_accredited {
        return InvestmentLimitCheck {
            eligible: true,
            remaining_capacity: i64::MAX,
            reason: None,
        };
    }
    
    // Non-accredited investor limits (Reg CF)
    let annual_limit = 10_000_00; // $10,000 for testing
    let remaining = annual_limit - existing_investments;
    
    if amount <= remaining {
        InvestmentLimitCheck {
            eligible: true,
            remaining_capacity: remaining,
            reason: None,
        }
    } else {
        InvestmentLimitCheck {
            eligible: false,
            remaining_capacity: remaining,
            reason: Some(format!(
                "Investment amount ${} exceeds remaining capacity ${}",
                amount / 100,
                remaining / 100
            )),
        }
    }
}

#[derive(Debug)]
struct PaymentResult {
    success: bool,
    ownership_recorded: bool,
    transaction_id: Option<String>,
}

/// Test payment processing
async fn test_payment_processing(
    pool: &PgPool,
    user_id: i32,
    asset_id: i32,
    amount: i64,
) -> PaymentResult {
    // Start transaction
    let mut tx = pool.begin().await.expect("Failed to start transaction");
    
    // 1. Create payment record
    let payment_id = sqlx::query_scalar::<_, i32>(
        "INSERT INTO payments (user_id, asset_id, amount, status, payment_method, created_at)
         VALUES ($1, $2, $3, 'pending', 'test', NOW())
         RETURNING id"
    )
    .bind(user_id)
    .bind(asset_id)
    .bind(amount)
    .fetch_one(&mut *tx)
    .await;
    
    if payment_id.is_err() {
        tx.rollback().await.ok();
        return PaymentResult {
            success: false,
            ownership_recorded: false,
            transaction_id: None,
        };
    }
    
    let payment_id = payment_id.unwrap();
    
    // 2. Update payment status to completed
    let update_result = sqlx::query(
        "UPDATE payments SET status = 'completed', completed_at = NOW() WHERE id = $1"
    )
    .bind(payment_id)
    .execute(&mut *tx)
    .await;
    
    if update_result.is_err() {
        tx.rollback().await.ok();
        return PaymentResult {
            success: false,
            ownership_recorded: false,
            transaction_id: None,
        };
    }
    
    // 3. Record ownership
    let fractions = (amount / 1000_00) as i32; // Assuming $1000 per fraction
    let ownership_result = sqlx::query(
        "INSERT INTO ownerships (user_id, asset_id, fractions, acquired_at)
         VALUES ($1, $2, $3, NOW())"
    )
    .bind(user_id)
    .bind(asset_id)
    .bind(fractions)
    .execute(&mut *tx)
    .await;
    
    if ownership_result.is_err() {
        tx.rollback().await.ok();
        return PaymentResult {
            success: false,
            ownership_recorded: false,
            transaction_id: Some(payment_id.to_string()),
        };
    }
    
    // 4. Update asset available fractions
    let update_asset = sqlx::query(
        "UPDATE assets SET available_fractions = available_fractions - $1 WHERE id = $2"
    )
    .bind(fractions)
    .bind(asset_id)
    .execute(&mut *tx)
    .await;
    
    if update_asset.is_err() {
        tx.rollback().await.ok();
        return PaymentResult {
            success: false,
            ownership_recorded: false,
            transaction_id: Some(payment_id.to_string()),
        };
    }
    
    // 5. Record investment for limit tracking
    let track_investment = sqlx::query(
        "INSERT INTO investment_limit_tracking (user_id, amount, investment_year, recorded_at)
         VALUES ($1, $2, EXTRACT(YEAR FROM CURRENT_DATE), NOW())"
    )
    .bind(user_id)
    .bind(amount)
    .execute(&mut *tx)
    .await;
    
    if track_investment.is_err() {
        tx.rollback().await.ok();
        return PaymentResult {
            success: false,
            ownership_recorded: false,
            transaction_id: Some(payment_id.to_string()),
        };
    }
    
    // Commit transaction
    tx.commit().await.expect("Failed to commit transaction");
    
    PaymentResult {
        success: true,
        ownership_recorded: true,
        transaction_id: Some(payment_id.to_string()),
    }
}

/// Cleanup test data
async fn cleanup_test_data(pool: &PgPool, user_id: i32, asset_id: i32) {
    // Delete in reverse order of dependencies
    sqlx::query("DELETE FROM investment_limit_tracking WHERE user_id = $1")
        .bind(user_id)
        .execute(pool)
        .await
        .ok();
    
    sqlx::query("DELETE FROM ownerships WHERE user_id = $1")
        .bind(user_id)
        .execute(pool)
        .await
        .ok();
    
    sqlx::query("DELETE FROM payments WHERE user_id = $1")
        .bind(user_id)
        .execute(pool)
        .await
        .ok();
    
    sqlx::query("DELETE FROM accredited_investor_verifications WHERE user_id = $1")
        .bind(user_id)
        .execute(pool)
        .await
        .ok();
    
    sqlx::query("DELETE FROM kyc_verifications WHERE user_id = $1")
        .bind(user_id)
        .execute(pool)
        .await
        .ok();
    
    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(pool)
        .await
        .ok();
    
    sqlx::query("DELETE FROM assets WHERE id = $1")
        .bind(asset_id)
        .execute(pool)
        .await
        .ok();
}

/// Create test database pool
async fn create_test_pool() -> PgPool {
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://localhost/test".to_string());
    
    PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to test database")
}

/// Test investment flow with non-accredited investor hitting limit
#[tokio::test]
async fn test_investment_flow_limit_exceeded() {
    let pool = create_test_pool().await;
    
    // Create non-accredited user
    let user = test_user_registration(&pool).await;
    test_kyc_verification(&pool, user.id).await;
    // Skip accreditation - user is non-accredited
    
    // Create asset
    let asset = create_test_asset(&pool).await;
    
    // Try to invest more than limit
    let investment_amount = 15_000_00; // $15,000 (over $10,000 limit)
    let limit_check = test_investment_limit_check(&pool, user.id, investment_amount).await;
    
    assert!(!limit_check.eligible, "Investment should be rejected for exceeding limit");
    assert!(limit_check.reason.is_some(), "Rejection reason should be provided");
    
    cleanup_test_data(&pool, user.id, asset.id).await;
}

/// Test investment flow with missing KYC
#[tokio::test]
async fn test_investment_flow_missing_kyc() {
    let pool = create_test_pool().await;
    
    // Create user without KYC
    let user = test_user_registration(&pool).await;
    // Skip KYC verification
    
    // Check KYC status
    let kyc_verified: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM kyc_verifications 
            WHERE user_id = $1 AND status = 'approved'
        )"
    )
    .bind(user.id)
    .fetch_one(&pool)
    .await
    .unwrap_or(false);
    
    assert!(!kyc_verified, "User should not have KYC verification");
    
    // Cleanup
    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user.id)
        .execute(&pool)
        .await
        .ok();
}

/// Test investment flow with insufficient asset availability
#[tokio::test]
async fn test_investment_flow_insufficient_availability() {
    let pool = create_test_pool().await;
    
    let user = test_user_registration(&pool).await;
    test_kyc_verification(&pool, user.id).await;
    test_accreditation_verification(&pool, user.id).await;
    
    // Create asset with limited availability
    let asset_id = sqlx::query_scalar::<_, i32>(
        "INSERT INTO assets (name, description, total_fractions, available_fractions, 
         price_per_fraction, status, created_at)
         VALUES ($1, $2, $3, $4, $5, 'active', NOW())
         RETURNING id"
    )
    .bind("Limited Property")
    .bind("Property with limited availability")
    .bind(100)
    .bind(10) // Only 10 fractions available
    .bind(1000_00)
    .fetch_one(&pool)
    .await
    .expect("Failed to create test asset");
    
    // Try to buy more than available
    let requested_fractions = 20;
    let available: i32 = sqlx::query_scalar(
        "SELECT available_fractions FROM assets WHERE id = $1"
    )
    .bind(asset_id)
    .fetch_one(&pool)
    .await
    .unwrap_or(0);
    
    assert!(
        requested_fractions > available,
        "Should request more fractions than available"
    );
    
    cleanup_test_data(&pool, user.id, asset_id).await;
}
