use backend::error::AppError;
use backend::models::securities_exemption::{
    CreateExemptionRequest, ExemptionType,
};
use backend::repositories::securities_exemption::SecuritiesExemptionRepository;
use backend::services::securities_exemption::SecuritiesExemptionService;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::PgPool;
use uuid::Uuid;

/// Helper to create test database pool
async fn setup_test_db() -> PgPool {
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost/coownership_test".to_string());
    
    PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to test database")
}

/// Test: Create exemption with Reg A Tier 1
#[tokio::test]
async fn test_create_exemption_reg_a_tier1() {
    let pool = setup_test_db().await;
    let repository = SecuritiesExemptionRepository::new(pool.clone());
    let service = SecuritiesExemptionService::new(repository);

    let asset_id = Uuid::new_v4();
    let request = CreateExemptionRequest {
        asset_id,
        exemption_type: ExemptionType::RegATier1,
        max_offering_amount: dec!(15000000), // $15M
        state_registrations: vec!["CA".to_string(), "NY".to_string()],
    };

    let result = service.create_exemption(request).await;
    assert!(result.is_ok(), "Failed to create exemption: {:?}", result.err());

    let response = result.unwrap();
    assert_eq!(response.asset_id, asset_id);
    assert_eq!(response.exemption_type, "REG_A_TIER_1");
    assert_eq!(response.status, "DRAFT");
    assert_eq!(response.max_offering_amount, dec!(15000000));
    assert_eq!(response.current_offering_amount, dec!(0));
}

/// Test: Create exemption with Reg A Tier 2
#[tokio::test]
async fn test_create_exemption_reg_a_tier2() {
    let pool = setup_test_db().await;
    let repository = SecuritiesExemptionRepository::new(pool.clone());
    let service = SecuritiesExemptionService::new(repository);

    let asset_id = Uuid::new_v4();
    let request = CreateExemptionRequest {
        asset_id,
        exemption_type: ExemptionType::RegATier2,
        max_offering_amount: dec!(50000000), // $50M
        state_registrations: vec![],
    };

    let result = service.create_exemption(request).await;
    assert!(result.is_ok());

    let response = result.unwrap();
    assert_eq!(response.exemption_type, "REG_A_TIER_2");
    assert_eq!(response.max_offering_amount, dec!(50000000));
}

/// Test: Create exemption with Reg D 506(b)
#[tokio::test]
async fn test_create_exemption_reg_d_506b() {
    let pool = setup_test_db().await;
    let repository = SecuritiesExemptionRepository::new(pool.clone());
    let service = SecuritiesExemptionService::new(repository);

    let asset_id = Uuid::new_v4();
    let request = CreateExemptionRequest {
        asset_id,
        exemption_type: ExemptionType::RegD506B,
        max_offering_amount: dec!(100000000), // $100M (unlimited but set a cap)
        state_registrations: vec!["CA".to_string()],
    };

    let result = service.create_exemption(request).await;
    assert!(result.is_ok());

    let response = result.unwrap();
    assert_eq!(response.exemption_type, "REG_D_506B");
}

/// Test: Create exemption with Reg D 506(c)
#[tokio::test]
async fn test_create_exemption_reg_d_506c() {
    let pool = setup_test_db().await;
    let repository = SecuritiesExemptionRepository::new(pool.clone());
    let service = SecuritiesExemptionService::new(repository);

    let asset_id = Uuid::new_v4();
    let request = CreateExemptionRequest {
        asset_id,
        exemption_type: ExemptionType::RegD506C,
        max_offering_amount: dec!(75000000), // $75M
        state_registrations: vec![],
    };

    let result = service.create_exemption(request).await;
    assert!(result.is_ok());

    let response = result.unwrap();
    assert_eq!(response.exemption_type, "REG_D_506C");
}

/// Test: Create exemption with Reg CF
#[tokio::test]
async fn test_create_exemption_reg_cf() {
    let pool = setup_test_db().await;
    let repository = SecuritiesExemptionRepository::new(pool.clone());
    let service = SecuritiesExemptionService::new(repository);

    let asset_id = Uuid::new_v4();
    let request = CreateExemptionRequest {
        asset_id,
        exemption_type: ExemptionType::RegCF,
        max_offering_amount: dec!(4000000), // $4M
        state_registrations: vec![],
    };

    let result = service.create_exemption(request).await;
    assert!(result.is_ok());

    let response = result.unwrap();
    assert_eq!(response.exemption_type, "REG_CF");
    assert_eq!(response.max_offering_amount, dec!(4000000));
}

/// Test: Reject exemption exceeding type limit
#[tokio::test]
async fn test_create_exemption_exceeds_limit() {
    let pool = setup_test_db().await;
    let repository = SecuritiesExemptionRepository::new(pool.clone());
    let service = SecuritiesExemptionService::new(repository);

    let asset_id = Uuid::new_v4();
    let request = CreateExemptionRequest {
        asset_id,
        exemption_type: ExemptionType::RegATier1,
        max_offering_amount: dec!(25000000), // $25M exceeds $20M limit
        state_registrations: vec![],
    };

    let result = service.create_exemption(request).await;
    assert!(result.is_err());
    
    match result.err().unwrap() {
        AppError::ValidationError(msg) => {
            assert!(msg.contains("exceeds"));
            assert!(msg.contains("limit"));
        }
        _ => panic!("Expected ValidationError"),
    }
}

/// Test: Record offering amount
#[tokio::test]
async fn test_record_offering_amount() {
    let pool = setup_test_db().await;
    let repository = SecuritiesExemptionRepository::new(pool.clone());
    let service = SecuritiesExemptionService::new(repository);

    // Create exemption
    let asset_id = Uuid::new_v4();
    let request = CreateExemptionRequest {
        asset_id,
        exemption_type: ExemptionType::RegCF,
        max_offering_amount: dec!(5000000),
        state_registrations: vec![],
    };

    let exemption_response = service.create_exemption(request).await.unwrap();
    
    // Activate the exemption
    service.update_status(exemption_response.exemption_id, "ACTIVE").await.unwrap();

    // Record offering amount
    let investor_id = Uuid::new_v4();
    let amount = dec!(100000);
    
    let result = service
        .record_offering_amount(exemption_response.exemption_id, investor_id, amount, None)
        .await;
    
    assert!(result.is_ok());

    // Verify total offering amount
    let total = service
        .get_total_offering_amount(exemption_response.exemption_id)
        .await
        .unwrap();
    
    assert_eq!(total, amount);
}

/// Test: Can accept investment
#[tokio::test]
async fn test_can_accept_investment() {
    let pool = setup_test_db().await;
    let repository = SecuritiesExemptionRepository::new(pool.clone());
    let service = SecuritiesExemptionService::new(repository);

    // Create exemption
    let asset_id = Uuid::new_v4();
    let request = CreateExemptionRequest {
        asset_id,
        exemption_type: ExemptionType::RegCF,
        max_offering_amount: dec!(1000000), // $1M
        state_registrations: vec![],
    };

    let exemption_response = service.create_exemption(request).await.unwrap();
    
    // Activate the exemption
    service.update_status(exemption_response.exemption_id, "ACTIVE").await.unwrap();

    // Test can accept within limit
    let can_accept = service
        .can_accept_investment(exemption_response.exemption_id, dec!(500000))
        .await
        .unwrap();
    
    assert!(can_accept);

    // Record some investments
    let investor_id = Uuid::new_v4();
    service
        .record_offering_amount(exemption_response.exemption_id, investor_id, dec!(800000), None)
        .await
        .unwrap();

    // Test can accept remaining amount
    let can_accept = service
        .can_accept_investment(exemption_response.exemption_id, dec!(200000))
        .await
        .unwrap();
    
    assert!(can_accept);

    // Test cannot accept amount exceeding limit
    let can_accept = service
        .can_accept_investment(exemption_response.exemption_id, dec!(300000))
        .await
        .unwrap();
    
    assert!(!can_accept);
}

/// Test: Generate Form D for Reg D exemption
#[tokio::test]
async fn test_generate_form_d() {
    let pool = setup_test_db().await;
    let repository = SecuritiesExemptionRepository::new(pool.clone());
    let service = SecuritiesExemptionService::new(repository);

    // Create Reg D 506(b) exemption
    let asset_id = Uuid::new_v4();
    let request = CreateExemptionRequest {
        asset_id,
        exemption_type: ExemptionType::RegD506B,
        max_offering_amount: dec!(10000000),
        state_registrations: vec!["CA".to_string(), "NY".to_string()],
    };

    let exemption_response = service.create_exemption(request).await.unwrap();

    // Generate Form D
    let form_d = service
        .generate_form_d(
            exemption_response.exemption_id,
            "Test Issuer LLC".to_string(),
            "123 Main St, San Francisco, CA 94102".to_string(),
            "415-555-1234".to_string(),
            "Delaware".to_string(),
            "12-3456789".to_string(),
            "Real Estate".to_string(),
            Some("$1M - $5M".to_string()),
        )
        .await;

    assert!(form_d.is_ok());
    
    let form_d_data = form_d.unwrap();
    assert_eq!(form_d_data.issuer_name, "Test Issuer LLC");
    assert_eq!(form_d_data.offering_type, "REG_D_506B");
    assert_eq!(form_d_data.total_offering_amount, dec!(10000000));
    assert!(form_d_data.federal_exemptions.contains(&"Rule 506(b)".to_string()));
}

/// Test: Get required state registrations
#[tokio::test]
async fn test_get_required_state_registrations() {
    let pool = setup_test_db().await;
    let repository = SecuritiesExemptionRepository::new(pool.clone());
    let service = SecuritiesExemptionService::new(repository);

    // Create exemption with state registrations
    let asset_id = Uuid::new_v4();
    let request = CreateExemptionRequest {
        asset_id,
        exemption_type: ExemptionType::RegD506B,
        max_offering_amount: dec!(5000000),
        state_registrations: vec!["CA".to_string(), "NY".to_string(), "TX".to_string()],
    };

    let exemption_response = service.create_exemption(request).await.unwrap();

    // Get required state registrations
    let registrations = service
        .get_required_state_registrations(exemption_response.exemption_id)
        .await
        .unwrap();

    assert_eq!(registrations.len(), 3);
    
    // Verify all states are present
    let state_codes: Vec<String> = registrations.iter().map(|r| r.state_code.clone()).collect();
    assert!(state_codes.contains(&"CA".to_string()));
    assert!(state_codes.contains(&"NY".to_string()));
    assert!(state_codes.contains(&"TX".to_string()));

    // Verify registration type for Reg D
    for registration in registrations {
        assert_eq!(registration.registration_type, "NOTICE_FILING");
        assert_eq!(registration.status, "REQUIRED");
    }
}

/// Test: Get remaining capacity
#[tokio::test]
async fn test_get_remaining_capacity() {
    let pool = setup_test_db().await;
    let repository = SecuritiesExemptionRepository::new(pool.clone());
    let service = SecuritiesExemptionService::new(repository);

    // Create exemption
    let asset_id = Uuid::new_v4();
    let request = CreateExemptionRequest {
        asset_id,
        exemption_type: ExemptionType::RegCF,
        max_offering_amount: dec!(2000000),
        state_registrations: vec![],
    };

    let exemption_response = service.create_exemption(request).await.unwrap();
    
    // Activate the exemption
    service.update_status(exemption_response.exemption_id, "ACTIVE").await.unwrap();

    // Initial capacity should be full amount
    let capacity = service
        .get_remaining_capacity(exemption_response.exemption_id)
        .await
        .unwrap();
    
    assert_eq!(capacity, dec!(2000000));

    // Record investment
    let investor_id = Uuid::new_v4();
    service
        .record_offering_amount(exemption_response.exemption_id, investor_id, dec!(750000), None)
        .await
        .unwrap();

    // Remaining capacity should be reduced
    let capacity = service
        .get_remaining_capacity(exemption_response.exemption_id)
        .await
        .unwrap();
    
    assert_eq!(capacity, dec!(1250000));
}
