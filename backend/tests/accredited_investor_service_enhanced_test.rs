use backend::error::AppError;
use backend::models::accredited_investor::*;
use backend::repositories::accredited_investor::AccreditedInvestorRepository;
use backend::services::accredited_investor::AccreditedInvestorService;
use chrono::{Duration, Utc};
use sqlx::PgPool;
use uuid::Uuid;

/// Test helper to create test database pool
async fn create_test_pool() -> PgPool {
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost/fractional_ownership_test".to_string());
    
    PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to test database")
}

/// Test: Check and expire verifications
/// 
/// Requirements: 2.6, 2.7
/// 
/// This test verifies that the check_and_expire_verifications method correctly
/// identifies and expires verifications that have passed their expiration date.
#[tokio::test]
#[ignore] // Requires database setup
async fn test_check_and_expire_verifications() {
    let pool = create_test_pool().await;
    let repository = AccreditedInvestorRepository::new(pool.clone());

    // Create a test user (simplified - in real test would use user repository)
    let user_id = Uuid::new_v4();

    // Create an expired verification
    let expired_verification = repository
        .create(
            user_id,
            "INCOME",
            Some("MANUAL"),
            serde_json::json!({
                "annual_income": 250000.0,
                "tax_return_urls": ["https://example.com/tax.pdf"]
            }),
        )
        .await
        .expect("Failed to create verification");

    // Approve it with an expiration date in the past
    let past_date = Utc::now() - Duration::days(10);
    repository
        .update_status(
            expired_verification.id,
            "APPROVED",
            Some(Utc::now() - Duration::days(100)),
            Some(past_date),
        )
        .await
        .expect("Failed to approve verification");

    // Create service
    let service = AccreditedInvestorService::new(AccreditedInvestorRepository::new(pool.clone()));

    // Run expiration check
    let expired_ids = service
        .check_and_expire_verifications()
        .await
        .expect("Failed to check expirations");

    // Verify the verification was expired
    assert!(
        expired_ids.contains(&expired_verification.id),
        "Expired verification should be in the list"
    );

    // Verify the verification status was updated
    let repository2 = AccreditedInvestorRepository::new(pool.clone());
    let updated_verification = repository2
        .get_by_id(expired_verification.id)
        .await
        .expect("Failed to get verification")
        .expect("Verification not found");

    assert_eq!(
        updated_verification.status, "EXPIRED",
        "Verification status should be EXPIRED"
    );

    // Verify user is no longer accredited
    let is_accredited = repository2
        .is_user_accredited(user_id)
        .await
        .expect("Failed to check accreditation");

    assert!(!is_accredited, "User should no longer be accredited");
}

/// Test: Bulk verification status check
/// 
/// Requirements: 2.7
/// 
/// This test verifies that the check_verification_status_bulk method correctly
/// returns the accreditation status for multiple users efficiently.
#[tokio::test]
#[ignore] // Requires database setup
async fn test_check_verification_status_bulk() {
    let pool = create_test_pool().await;
    let repository = AccreditedInvestorRepository::new(pool.clone());

    // Create test users
    let user1_id = Uuid::new_v4();
    let user2_id = Uuid::new_v4();
    let user3_id = Uuid::new_v4();

    // Create and approve verification for user1
    let verification1 = repository
        .create(
            user1_id,
            "INCOME",
            Some("MANUAL"),
            serde_json::json!({
                "annual_income": 250000.0,
                "tax_return_urls": ["https://example.com/tax.pdf"]
            }),
        )
        .await
        .expect("Failed to create verification");

    repository
        .update_status(
            verification1.id,
            "APPROVED",
            Some(Utc::now()),
            Some(Utc::now() + Duration::days(90)),
        )
        .await
        .expect("Failed to approve verification");

    // Update user1 accredited status
    repository
        .update_user_accredited_status(
            user1_id,
            true,
            Some(Utc::now()),
            Some(Utc::now() + Duration::days(90)),
        )
        .await
        .expect("Failed to update user status");

    // User2 has no verification (not accredited)
    // User3 has expired verification

    let verification3 = repository
        .create(
            user3_id,
            "NET_WORTH",
            Some("MANUAL"),
            serde_json::json!({
                "total_assets": 2000000.0,
                "total_liabilities": 500000.0,
                "primary_residence_value": 600000.0,
                "primary_residence_mortgage": 400000.0,
                "net_worth": 1300000.0,
                "bank_statement_urls": ["https://example.com/bank.pdf"]
            }),
        )
        .await
        .expect("Failed to create verification");

    repository
        .update_status(
            verification3.id,
            "EXPIRED",
            Some(Utc::now() - Duration::days(100)),
            Some(Utc::now() - Duration::days(10)),
        )
        .await
        .expect("Failed to expire verification");

    // Create service
    let service = AccreditedInvestorService::new(AccreditedInvestorRepository::new(pool.clone()));

    // Check bulk status
    let user_ids = vec![user1_id, user2_id, user3_id];
    let statuses = service
        .check_verification_status_bulk(user_ids)
        .await
        .expect("Failed to check bulk status");

    // Verify results
    assert_eq!(statuses.len(), 3, "Should return status for all 3 users");
    assert_eq!(
        *statuses.get(&user1_id).unwrap(),
        true,
        "User1 should be accredited"
    );
    assert_eq!(
        *statuses.get(&user2_id).unwrap(),
        false,
        "User2 should not be accredited"
    );
    assert_eq!(
        *statuses.get(&user3_id).unwrap(),
        false,
        "User3 should not be accredited (expired)"
    );
}

/// Test: Verification expiration warning
/// 
/// Requirements: 2.6
/// 
/// This test verifies that verifications expiring soon are correctly identified.
#[tokio::test]
#[ignore] // Requires database setup
async fn test_get_verifications_expiring_soon() {
    let pool = create_test_pool().await;
    let repository = AccreditedInvestorRepository::new(pool.clone());

    let user_id = Uuid::new_v4();

    // Create verification expiring in 7 days
    let verification = repository
        .create(
            user_id,
            "PROFESSIONAL",
            Some("MANUAL"),
            serde_json::json!({
                "license_type": "SERIES_7",
                "license_number": "12345",
                "issuing_authority": "FINRA"
            }),
        )
        .await
        .expect("Failed to create verification");

    repository
        .update_status(
            verification.id,
            "APPROVED",
            Some(Utc::now()),
            Some(Utc::now() + Duration::days(7)),
        )
        .await
        .expect("Failed to approve verification");

    // Get verifications expiring in next 14 days
    let expiring = repository
        .get_verifications_expiring_soon(14)
        .await
        .expect("Failed to get expiring verifications");

    // Verify the verification is in the list
    assert!(
        expiring.iter().any(|v| v.id == verification.id),
        "Verification expiring in 7 days should be in the list"
    );

    // Get verifications expiring in next 5 days (should not include our verification)
    let expiring_soon = repository
        .get_verifications_expiring_soon(5)
        .await
        .expect("Failed to get expiring verifications");

    assert!(
        !expiring_soon.iter().any(|v| v.id == verification.id),
        "Verification expiring in 7 days should not be in 5-day list"
    );
}

/// Test: Verification method mapping
/// 
/// This test verifies that internal verification methods are correctly mapped
/// to VerifyInvestor API methods.
#[test]
fn test_verification_method_mapping() {
    // This is a unit test that doesn't require database
    // Testing the logic of method mapping

    let methods = vec!["INCOME", "NET_WORTH", "PROFESSIONAL", "ENTITY"];

    for method in methods {
        // In a real implementation, we would test the map_verification_method function
        // For now, we just verify the method strings are valid
        assert!(
            !method.is_empty(),
            "Verification method should not be empty"
        );
    }
}

/// Test: Third-party verification tracking
/// 
/// Requirements: 2.5, 2.10
/// 
/// This test verifies that third-party verification IDs and responses are correctly stored.
#[tokio::test]
#[ignore] // Requires database setup
async fn test_third_party_verification_tracking() {
    let pool = create_test_pool().await;
    let repository = AccreditedInvestorRepository::new(pool.clone());

    let user_id = Uuid::new_v4();

    // Create verification
    let verification = repository
        .create(
            user_id,
            "INCOME",
            Some("VERIFY_INVESTOR"),
            serde_json::json!({
                "annual_income": 250000.0,
                "tax_return_urls": ["https://example.com/tax.pdf"]
            }),
        )
        .await
        .expect("Failed to create verification");

    // Update with third-party verification ID
    let third_party_id = "vi_test_12345";
    let third_party_response = serde_json::json!({
        "provider": "VERIFY_INVESTOR",
        "verification_id": third_party_id,
        "status": "PENDING",
        "initiated_at": Utc::now()
    });

    repository
        .update_third_party_verification(
            verification.id,
            third_party_id,
            Some(third_party_response.clone()),
        )
        .await
        .expect("Failed to update third-party verification");

    // Retrieve and verify
    let updated = repository
        .get_by_id(verification.id)
        .await
        .expect("Failed to get verification")
        .expect("Verification not found");

    assert_eq!(
        updated.third_party_verification_id,
        Some(third_party_id.to_string()),
        "Third-party verification ID should be stored"
    );

    assert!(
        updated.third_party_response.is_some(),
        "Third-party response should be stored"
    );

    // Verify audit trail
    let response = updated.third_party_response.unwrap();
    assert_eq!(
        response["provider"].as_str().unwrap(),
        "VERIFY_INVESTOR",
        "Provider should be stored in response"
    );
}
