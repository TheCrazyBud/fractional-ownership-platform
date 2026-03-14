use backend::error::AppError;
use backend::models::investment_limits::{EligibilityResult, InvestmentLimit, InvestmentRecord};
use backend::repositories::investment_limits::InvestmentLimitsRepository;
use backend::repositories::securities_exemption::SecuritiesExemptionRepository;
use backend::services::investment_limits::InvestmentLimitsService;
use chrono::{Duration, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use std::str::FromStr;
use uuid::Uuid;

/// Helper to create test database pool
async fn setup_test_db() -> PgPool {
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost/fractional_ownership_test".to_string());
    
    PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to test database")
}

/// Helper to create test service
fn create_test_service(pool: PgPool) -> InvestmentLimitsService {
    let repository = InvestmentLimitsRepository::new(pool.clone());
    let exemption_repository = SecuritiesExemptionRepository::new(pool);
    InvestmentLimitsService::new(repository, exemption_repository)
}

/// Helper to create test user
async fn create_test_user(pool: &PgPool) -> Uuid {
    let user_id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO users (id, email, wallet_address, kyc_status, created_at, updated_at)
        VALUES ($1, $2, $3, 'APPROVED', NOW(), NOW())
        "#,
    )
    .bind(user_id)
    .bind(format!("test_{}@example.com", user_id))
    .bind(format!("0x{}", user_id.simple()))
    .execute(pool)
    .await
    .expect("Failed to create test user");
    
    user_id
}

/// Helper to create test asset
async fn create_test_asset(pool: &PgPool, user_id: Uuid) -> Uuid {
    let asset_id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO assets (id, owner_id, title, description, asset_type, location, 
                           total_value, total_shares, available_shares, verification_status, 
                           created_at, updated_at)
        VALUES ($1, $2, 'Test Property', 'Test Description', 'REAL_ESTATE', 
                '{"address": "123 Test St", "city": "Test City", "state": "TS", "country": "US", "postal_code": "12345"}',
                1000000, 1000, 1000, 'VERIFIED', NOW(), NOW())
        "#,
    )
    .bind(asset_id)
    .bind(user_id)
    .execute(pool)
    .await
    .expect("Failed to create test asset");
    
    asset_id
}

/// Helper to create test exemption
async fn create_test_exemption(pool: &PgPool, asset_id: Uuid, exemption_type: &str) -> Uuid {
    let exemption_id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO securities_exemptions (id, asset_id, exemption_type, max_offering_amount, 
                                          current_offering_amount, accredited_only, status, 
                                          created_at, updated_at)
        VALUES ($1, $2, $3, 5000000, 0, false, 'ACTIVE', NOW(), NOW())
        "#,
    )
    .bind(exemption_id)
    .bind(asset_id)
    .bind(exemption_type)
    .execute(pool)
    .await
    .expect("Failed to create test exemption");
    
    exemption_id
}

/// Helper to cleanup test data
async fn cleanup_test_data(pool: &PgPool, user_id: Uuid) {
    // Delete in reverse order of foreign key dependencies
    let _ = sqlx::query("DELETE FROM investment_limit_tracking WHERE user_id = $1")
        .bind(user_id)
        .execute(pool)
        .await;
    
    let _ = sqlx::query("DELETE FROM investment_limits WHERE user_id = $1")
        .bind(user_id)
        .execute(pool)
        .await;
    
    let _ = sqlx::query("DELETE FROM securities_exemptions WHERE asset_id IN (SELECT id FROM assets WHERE owner_id = $1)")
        .bind(user_id)
        .execute(pool)
        .await;
    
    let _ = sqlx::query("DELETE FROM assets WHERE owner_id = $1")
        .bind(user_id)
        .execute(pool)
        .await;
    
    let _ = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(pool)
        .await;
}

#[tokio::test]
async fn test_calculate_reg_a_tier2_limit_non_accredited() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool.clone());
    let user_id = create_test_user(&pool).await;

    // Test: Non-accredited investor with income $100K and net worth $150K
    // Expected: 10% of greater value (net worth) = $15,000
    let income = Decimal::from(100_000);
    let net_worth = Decimal::from(150_000);

    let result = service
        .calculate_investment_limit(user_id, "REG_A_TIER_2", Some(income), Some(net_worth))
        .await;

    assert!(result.is_ok());
    let limit = result.unwrap();
    assert_eq!(limit.calculated_limit, Decimal::from(15_000));
    assert_eq!(limit.exemption_type, "REG_A_TIER_2");

    cleanup_test_data(&pool, user_id).await;
}

#[tokio::test]
async fn test_calculate_reg_a_tier2_limit_income_greater() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool.clone());
    let user_id = create_test_user(&pool).await;

    // Test: Income greater than net worth
    // Income $200K, net worth $100K
    // Expected: 10% of $200K = $20,000
    let income = Decimal::from(200_000);
    let net_worth = Decimal::from(100_000);

    let result = service
        .calculate_investment_limit(user_id, "REG_A_TIER_2", Some(income), Some(net_worth))
        .await;

    assert!(result.is_ok());
    let limit = result.unwrap();
    assert_eq!(limit.calculated_limit, Decimal::from(20_000));

    cleanup_test_data(&pool, user_id).await;
}

#[tokio::test]
async fn test_calculate_reg_cf_limit_low_income() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool.clone());
    let user_id = create_test_user(&pool).await;

    // Test: Both income and net worth below $124K threshold
    // Income $50K, net worth $60K
    // Expected: Greater of $2,500 or 5% of lesser ($50K) = $2,500
    let income = Decimal::from(50_000);
    let net_worth = Decimal::from(60_000);

    let result = service
        .calculate_investment_limit(user_id, "REG_CF", Some(income), Some(net_worth))
        .await;

    assert!(result.is_ok());
    let limit = result.unwrap();
    assert_eq!(limit.calculated_limit, Decimal::from(2_500));
    assert_eq!(limit.exemption_type, "REG_CF");

    cleanup_test_data(&pool, user_id).await;
}

#[tokio::test]
async fn test_calculate_reg_cf_limit_low_income_above_minimum() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool.clone());
    let user_id = create_test_user(&pool).await;

    // Test: Low income but 5% exceeds $2,500 minimum
    // Income $80K, net worth $70K
    // Expected: 5% of lesser ($70K) = $3,500
    let income = Decimal::from(80_000);
    let net_worth = Decimal::from(70_000);

    let result = service
        .calculate_investment_limit(user_id, "REG_CF", Some(income), Some(net_worth))
        .await;

    assert!(result.is_ok());
    let limit = result.unwrap();
    assert_eq!(limit.calculated_limit, Decimal::from(3_500));

    cleanup_test_data(&pool, user_id).await;
}

#[tokio::test]
async fn test_calculate_reg_cf_limit_high_income() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool.clone());
    let user_id = create_test_user(&pool).await;

    // Test: Both income and net worth above $124K threshold
    // Income $200K, net worth $150K
    // Expected: 10% of lesser ($150K) = $15,000
    let income = Decimal::from(200_000);
    let net_worth = Decimal::from(150_000);

    let result = service
        .calculate_investment_limit(user_id, "REG_CF", Some(income), Some(net_worth))
        .await;

    assert!(result.is_ok());
    let limit = result.unwrap();
    assert_eq!(limit.calculated_limit, Decimal::from(15_000));

    cleanup_test_data(&pool, user_id).await;
}

#[tokio::test]
async fn test_calculate_reg_cf_limit_very_low_income() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool.clone());
    let user_id = create_test_user(&pool).await;

    // Test: Very low income where 5% is less than $2,500
    // Income $30K, net worth $20K
    // Expected: $2,500 (minimum)
    let income = Decimal::from(30_000);
    let net_worth = Decimal::from(20_000);

    let result = service
        .calculate_investment_limit(user_id, "REG_CF", Some(income), Some(net_worth))
        .await;

    assert!(result.is_ok());
    let limit = result.unwrap();
    assert_eq!(limit.calculated_limit, Decimal::from(2_500));

    cleanup_test_data(&pool, user_id).await;
}

#[tokio::test]
async fn test_check_investment_eligibility_within_limit() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool.clone());
    let user_id = create_test_user(&pool).await;
    let asset_id = create_test_asset(&pool, user_id).await;
    let exemption_id = create_test_exemption(&pool, asset_id, "REG_CF").await;

    // Calculate limit first
    let income = Decimal::from(200_000);
    let net_worth = Decimal::from(150_000);
    let _ = service
        .calculate_investment_limit(user_id, "REG_CF", Some(income), Some(net_worth))
        .await
        .unwrap();

    // Test investment within limit ($10K out of $15K limit)
    let result = service
        .check_investment_eligibility(user_id, asset_id, Decimal::from(10_000))
        .await;

    assert!(result.is_ok());
    let eligibility = result.unwrap();
    assert!(eligibility.eligible);
    assert!(eligibility.reason.is_none());
    assert_eq!(eligibility.current_limit, Decimal::from(15_000));
    assert_eq!(eligibility.invested_amount, Decimal::ZERO);
    assert_eq!(eligibility.remaining_capacity, Decimal::from(15_000));

    cleanup_test_data(&pool, user_id).await;
}

#[tokio::test]
async fn test_check_investment_eligibility_exceeds_limit() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool.clone());
    let user_id = create_test_user(&pool).await;
    let asset_id = create_test_asset(&pool, user_id).await;
    let exemption_id = create_test_exemption(&pool, asset_id, "REG_CF").await;

    // Calculate limit first
    let income = Decimal::from(50_000);
    let net_worth = Decimal::from(60_000);
    let _ = service
        .calculate_investment_limit(user_id, "REG_CF", Some(income), Some(net_worth))
        .await
        .unwrap();

    // Test investment exceeding limit ($5K out of $2.5K limit)
    let result = service
        .check_investment_eligibility(user_id, asset_id, Decimal::from(5_000))
        .await;

    assert!(result.is_ok());
    let eligibility = result.unwrap();
    assert!(!eligibility.eligible);
    assert!(eligibility.reason.is_some());
    assert_eq!(eligibility.current_limit, Decimal::from(2_500));

    cleanup_test_data(&pool, user_id).await;
}

#[tokio::test]
async fn test_record_investment_and_check_aggregate() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool.clone());
    let user_id = create_test_user(&pool).await;
    let asset_id = create_test_asset(&pool, user_id).await;
    let exemption_id = create_test_exemption(&pool, asset_id, "REG_CF").await;

    // Calculate limit
    let income = Decimal::from(200_000);
    let net_worth = Decimal::from(150_000);
    let _ = service
        .calculate_investment_limit(user_id, "REG_CF", Some(income), Some(net_worth))
        .await
        .unwrap();

    // Record first investment
    let result1 = service
        .record_investment(user_id, asset_id, exemption_id, Decimal::from(5_000))
        .await;
    assert!(result1.is_ok());

    // Check eligibility after first investment
    let eligibility1 = service
        .check_investment_eligibility(user_id, asset_id, Decimal::from(8_000))
        .await
        .unwrap();
    assert!(eligibility1.eligible); // $5K + $8K = $13K < $15K limit
    assert_eq!(eligibility1.invested_amount, Decimal::from(5_000));
    assert_eq!(eligibility1.remaining_capacity, Decimal::from(10_000));

    // Record second investment
    let result2 = service
        .record_investment(user_id, asset_id, exemption_id, Decimal::from(8_000))
        .await;
    assert!(result2.is_ok());

    // Check eligibility after second investment
    let eligibility2 = service
        .check_investment_eligibility(user_id, asset_id, Decimal::from(3_000))
        .await
        .unwrap();
    assert!(!eligibility2.eligible); // $13K + $3K = $16K > $15K limit
    assert_eq!(eligibility2.invested_amount, Decimal::from(13_000));
    assert_eq!(eligibility2.remaining_capacity, Decimal::from(2_000));

    cleanup_test_data(&pool, user_id).await;
}

#[tokio::test]
async fn test_get_remaining_capacity() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool.clone());
    let user_id = create_test_user(&pool).await;
    let asset_id = create_test_asset(&pool, user_id).await;
    let exemption_id = create_test_exemption(&pool, asset_id, "REG_A_TIER_2").await;

    // Calculate limit
    let income = Decimal::from(100_000);
    let net_worth = Decimal::from(150_000);
    let _ = service
        .calculate_investment_limit(user_id, "REG_A_TIER_2", Some(income), Some(net_worth))
        .await
        .unwrap();

    // Check initial capacity
    let capacity1 = service
        .get_remaining_capacity(user_id, "REG_A_TIER_2")
        .await
        .unwrap();
    assert_eq!(capacity1, Decimal::from(15_000));

    // Record investment
    let _ = service
        .record_investment(user_id, asset_id, exemption_id, Decimal::from(7_000))
        .await
        .unwrap();

    // Check remaining capacity
    let capacity2 = service
        .get_remaining_capacity(user_id, "REG_A_TIER_2")
        .await
        .unwrap();
    assert_eq!(capacity2, Decimal::from(8_000));

    cleanup_test_data(&pool, user_id).await;
}

#[tokio::test]
async fn test_get_investment_history() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool.clone());
    let user_id = create_test_user(&pool).await;
    let asset_id = create_test_asset(&pool, user_id).await;
    let exemption_id = create_test_exemption(&pool, asset_id, "REG_CF").await;

    // Calculate limit
    let income = Decimal::from(200_000);
    let net_worth = Decimal::from(150_000);
    let _ = service
        .calculate_investment_limit(user_id, "REG_CF", Some(income), Some(net_worth))
        .await
        .unwrap();

    // Record multiple investments
    let _ = service
        .record_investment(user_id, asset_id, exemption_id, Decimal::from(3_000))
        .await
        .unwrap();
    
    let _ = service
        .record_investment(user_id, asset_id, exemption_id, Decimal::from(5_000))
        .await
        .unwrap();
    
    let _ = service
        .record_investment(user_id, asset_id, exemption_id, Decimal::from(2_000))
        .await
        .unwrap();

    // Get investment history
    let now = Utc::now();
    let period_start = now - Duration::days(30);
    let period_end = now + Duration::days(1);

    let history = service
        .get_investment_history(user_id, period_start, period_end)
        .await
        .unwrap();

    assert_eq!(history.len(), 3);
    
    // Verify cumulative amounts
    assert_eq!(history[0].investment_amount, Decimal::from(2_000));
    assert_eq!(history[0].cumulative_amount, Decimal::from(10_000));
    
    assert_eq!(history[1].investment_amount, Decimal::from(5_000));
    assert_eq!(history[1].cumulative_amount, Decimal::from(8_000));
    
    assert_eq!(history[2].investment_amount, Decimal::from(3_000));
    assert_eq!(history[2].cumulative_amount, Decimal::from(3_000));

    cleanup_test_data(&pool, user_id).await;
}

#[tokio::test]
async fn test_calculate_limit_missing_income() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool.clone());
    let user_id = create_test_user(&pool).await;

    // Test: Missing income for Reg A Tier 2
    let result = service
        .calculate_investment_limit(user_id, "REG_A_TIER_2", None, Some(Decimal::from(150_000)))
        .await;

    assert!(result.is_err());
    match result {
        Err(AppError::ValidationError(msg)) => {
            assert!(msg.contains("Annual income required"));
        }
        _ => panic!("Expected ValidationError"),
    }

    cleanup_test_data(&pool, user_id).await;
}

#[tokio::test]
async fn test_calculate_limit_missing_net_worth() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool.clone());
    let user_id = create_test_user(&pool).await;

    // Test: Missing net worth for Reg CF
    let result = service
        .calculate_investment_limit(user_id, "REG_CF", Some(Decimal::from(100_000)), None)
        .await;

    assert!(result.is_err());
    match result {
        Err(AppError::ValidationError(msg)) => {
            assert!(msg.contains("Net worth required"));
        }
        _ => panic!("Expected ValidationError"),
    }

    cleanup_test_data(&pool, user_id).await;
}

#[tokio::test]
async fn test_reg_d_no_limits() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool.clone());
    let user_id = create_test_user(&pool).await;

    // Test: Reg D 506(b) has no investment limits
    let result = service
        .calculate_investment_limit(
            user_id,
            "REG_D_506B",
            Some(Decimal::from(50_000)),
            Some(Decimal::from(60_000)),
        )
        .await;

    assert!(result.is_ok());
    let limit = result.unwrap();
    assert_eq!(limit.calculated_limit, Decimal::MAX);

    cleanup_test_data(&pool, user_id).await;
}
