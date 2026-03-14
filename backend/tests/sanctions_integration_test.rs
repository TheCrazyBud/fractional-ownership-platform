use backend::error::AppError;
use backend::models::compliance::ComplianceRecordType;
use backend::repositories::compliance::ComplianceRepository;
use backend::services::sanctions::{SanctionsScreeningRequest, SanctionsService};
use sqlx::PgPool;
use uuid::Uuid;

/// Helper to create test database pool
async fn create_test_pool() -> PgPool {
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost/co_ownership_test".to_string());
    
    PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to test database")
}

/// Helper to create test sanctions service
async fn create_test_service(pool: PgPool) -> SanctionsService {
    let compliance_repo = ComplianceRepository::new(pool);
    SanctionsService::new(compliance_repo)
}

#[tokio::test]
async fn test_screen_sanctioned_country() {
    let pool = create_test_pool().await;
    let service = create_test_service(pool.clone()).await;
    
    // Initialize service (will use default sanctioned countries if OFAC download fails)
    service.initialize().await.expect("Failed to initialize");
    
    let user_id = Uuid::new_v4();
    
    // Test screening with sanctioned country
    let request = SanctionsScreeningRequest {
        user_id,
        full_name: Some("John Doe".to_string()),
        country: Some("KP".to_string()), // North Korea
        wallet_address: None,
        ip_address: None,
    };
    
    let result = service.screen_registration(request).await;
    assert!(result.is_ok());
    
    let response = result.unwrap();
    assert!(response.is_sanctioned);
    assert_eq!(response.match_type, Some("country".to_string()));
    assert!(response.match_details.is_some());
    
    // Verify record was stored
    let compliance_repo = ComplianceRepository::new(pool.clone());
    let records = compliance_repo
        .get_by_user_and_type(user_id, ComplianceRecordType::SanctionsCheck)
        .await
        .expect("Failed to get records");
    
    assert_eq!(records.len(), 1);
    let record_data = &records[0].data;
    assert_eq!(record_data.get("is_sanctioned").and_then(|v| v.as_bool()), Some(true));
}

#[tokio::test]
async fn test_screen_non_sanctioned_country() {
    let pool = create_test_pool().await;
    let service = create_test_service(pool.clone()).await;
    
    service.initialize().await.expect("Failed to initialize");
    
    let user_id = Uuid::new_v4();
    
    // Test screening with non-sanctioned country
    let request = SanctionsScreeningRequest {
        user_id,
        full_name: Some("Jane Smith".to_string()),
        country: Some("US".to_string()), // United States
        wallet_address: None,
        ip_address: None,
    };
    
    let result = service.screen_registration(request).await;
    assert!(result.is_ok());
    
    let response = result.unwrap();
    assert!(!response.is_sanctioned);
    assert_eq!(response.match_type, None);
    
    // Verify record was stored
    let compliance_repo = ComplianceRepository::new(pool.clone());
    let records = compliance_repo
        .get_by_user_and_type(user_id, ComplianceRecordType::SanctionsCheck)
        .await
        .expect("Failed to get records");
    
    assert_eq!(records.len(), 1);
    let record_data = &records[0].data;
    assert_eq!(record_data.get("is_sanctioned").and_then(|v| v.as_bool()), Some(false));
}

#[tokio::test]
async fn test_screen_transaction_sanctioned_country() {
    let pool = create_test_pool().await;
    let service = create_test_service(pool.clone()).await;
    
    service.initialize().await.expect("Failed to initialize");
    
    let user_id = Uuid::new_v4();
    let wallet_address = "SomeWalletAddress123";
    
    // Test transaction screening with sanctioned country
    let result = service.screen_transaction(user_id, wallet_address, Some("IR")).await;
    assert!(result.is_ok());
    
    let response = result.unwrap();
    assert!(response.is_sanctioned);
    assert_eq!(response.match_type, Some("country".to_string()));
}

#[tokio::test]
async fn test_screen_transaction_non_sanctioned() {
    let pool = create_test_pool().await;
    let service = create_test_service(pool.clone()).await;
    
    service.initialize().await.expect("Failed to initialize");
    
    let user_id = Uuid::new_v4();
    let wallet_address = "SomeWalletAddress456";
    
    // Test transaction screening with non-sanctioned country
    let result = service.screen_transaction(user_id, wallet_address, Some("GB")).await;
    assert!(result.is_ok());
    
    let response = result.unwrap();
    assert!(!response.is_sanctioned);
    assert_eq!(response.match_type, None);
}

#[tokio::test]
async fn test_is_country_sanctioned() {
    let pool = create_test_pool().await;
    let service = create_test_service(pool).await;
    
    service.initialize().await.expect("Failed to initialize");
    
    // Test sanctioned countries
    assert!(service.is_country_sanctioned("KP").await); // North Korea
    assert!(service.is_country_sanctioned("IR").await); // Iran
    assert!(service.is_country_sanctioned("SY").await); // Syria
    assert!(service.is_country_sanctioned("CU").await); // Cuba
    
    // Test non-sanctioned countries
    assert!(!service.is_country_sanctioned("US").await);
    assert!(!service.is_country_sanctioned("GB").await);
    assert!(!service.is_country_sanctioned("DE").await);
    assert!(!service.is_country_sanctioned("FR").await);
}

#[tokio::test]
async fn test_get_statistics() {
    let pool = create_test_pool().await;
    let service = create_test_service(pool).await;
    
    service.initialize().await.expect("Failed to initialize");
    
    let stats = service.get_statistics().await;
    
    // Should have at least the default sanctioned countries
    assert!(stats.total_countries >= 5);
    
    // Should have a last_updated timestamp after initialization
    assert!(stats.last_updated.is_some());
}

#[tokio::test]
async fn test_multiple_screenings_same_user() {
    let pool = create_test_pool().await;
    let service = create_test_service(pool.clone()).await;
    
    service.initialize().await.expect("Failed to initialize");
    
    let user_id = Uuid::new_v4();
    
    // First screening - clean
    let request1 = SanctionsScreeningRequest {
        user_id,
        full_name: Some("Alice Johnson".to_string()),
        country: Some("US".to_string()),
        wallet_address: None,
        ip_address: None,
    };
    
    let result1 = service.screen_registration(request1).await;
    assert!(result1.is_ok());
    assert!(!result1.unwrap().is_sanctioned);
    
    // Second screening - sanctioned
    let request2 = SanctionsScreeningRequest {
        user_id,
        full_name: Some("Alice Johnson".to_string()),
        country: Some("KP".to_string()), // Changed to North Korea
        wallet_address: None,
        ip_address: None,
    };
    
    let result2 = service.screen_registration(request2).await;
    assert!(result2.is_ok());
    assert!(result2.unwrap().is_sanctioned);
    
    // Verify both records were stored
    let compliance_repo = ComplianceRepository::new(pool.clone());
    let records = compliance_repo
        .get_by_user_and_type(user_id, ComplianceRecordType::SanctionsCheck)
        .await
        .expect("Failed to get records");
    
    assert_eq!(records.len(), 2);
}

#[tokio::test]
async fn test_case_insensitive_country_check() {
    let pool = create_test_pool().await;
    let service = create_test_service(pool).await;
    
    service.initialize().await.expect("Failed to initialize");
    
    // Test with lowercase country codes
    assert!(service.is_country_sanctioned("kp").await);
    assert!(service.is_country_sanctioned("ir").await);
    assert!(service.is_country_sanctioned("sy").await);
    
    // Test with mixed case
    assert!(service.is_country_sanctioned("Kp").await);
    assert!(service.is_country_sanctioned("Ir").await);
}
