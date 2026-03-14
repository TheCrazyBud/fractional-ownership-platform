use super::*;
use crate::models::compliance::ComplianceRecordType;
use crate::repositories::compliance::ComplianceRepository;
use crate::repositories::user::UserRepository;
use sqlx::PgPool;
use std::net::IpAddr;

// Helper function to create test jurisdiction service
async fn create_test_service(pool: PgPool) -> JurisdictionService {
    let compliance_repo = ComplianceRepository::new(pool.clone());
    let user_repo = UserRepository::new(pool);
    
    JurisdictionService::new(compliance_repo, user_repo).unwrap()
}

#[tokio::test]
async fn test_load_us_jurisdiction_rules() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool).await;
    
    let rules = service.load_jurisdiction_rules("US", None).await.unwrap();
    
    // US should have accredited investor requirement
    assert!(rules.iter().any(|r| matches!(r.rule_type, RuleType::AccreditedInvestorRequired)));
}

#[tokio::test]
async fn test_load_us_california_rules() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool).await;
    
    let rules = service.load_jurisdiction_rules("US", Some("CA")).await.unwrap();
    
    // California should have investment limit
    assert!(rules.iter().any(|r| matches!(r.rule_type, RuleType::InvestmentLimit)));
    
    // Check the limit is $100,000
    let limit_rule = rules.iter().find(|r| matches!(r.rule_type, RuleType::InvestmentLimit)).unwrap();
    assert_eq!(limit_rule.parameters.get("max_investment_usd").unwrap().as_f64().unwrap(), 100000.0);
}

#[tokio::test]
async fn test_load_us_new_york_rules() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool).await;
    
    let rules = service.load_jurisdiction_rules("US", Some("NY")).await.unwrap();
    
    // New York should have investment limit and holding period
    assert!(rules.iter().any(|r| matches!(r.rule_type, RuleType::InvestmentLimit)));
    assert!(rules.iter().any(|r| matches!(r.rule_type, RuleType::HoldingPeriod)));
    
    // Check the limit is $50,000
    let limit_rule = rules.iter().find(|r| matches!(r.rule_type, RuleType::InvestmentLimit)).unwrap();
    assert_eq!(limit_rule.parameters.get("max_investment_usd").unwrap().as_f64().unwrap(), 50000.0);
    
    // Check holding period is 365 days
    let holding_rule = rules.iter().find(|r| matches!(r.rule_type, RuleType::HoldingPeriod)).unwrap();
    assert_eq!(holding_rule.parameters.get("holding_period_days").unwrap().as_i64().unwrap(), 365);
}

#[tokio::test]
async fn test_load_uk_rules() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool).await;
    
    let rules = service.load_jurisdiction_rules("GB", None).await.unwrap();
    
    // UK should have investment limit
    assert!(rules.iter().any(|r| matches!(r.rule_type, RuleType::InvestmentLimit)));
}

#[tokio::test]
async fn test_load_restricted_country_rules() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool).await;
    
    // Test China
    let rules = service.load_jurisdiction_rules("CN", None).await.unwrap();
    assert!(rules.iter().any(|r| matches!(r.rule_type, RuleType::Restricted)));
    
    // Test North Korea
    let rules = service.load_jurisdiction_rules("KP", None).await.unwrap();
    assert!(rules.iter().any(|r| matches!(r.rule_type, RuleType::Restricted)));
    
    // Test Iran
    let rules = service.load_jurisdiction_rules("IR", None).await.unwrap();
    assert!(rules.iter().any(|r| matches!(r.rule_type, RuleType::Restricted)));
    
    // Test Syria
    let rules = service.load_jurisdiction_rules("SY", None).await.unwrap();
    assert!(rules.iter().any(|r| matches!(r.rule_type, RuleType::Restricted)));
}

#[tokio::test]
async fn test_check_purchase_eligibility_within_limit() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool).await;
    
    let rules = service.load_jurisdiction_rules("US", Some("CA")).await.unwrap();
    
    let parameters = serde_json::json!({
        "investment_amount_usd": 50000.0,
        "is_accredited_investor": false,
        "asset_type": "REAL_ESTATE"
    });
    
    let result = service.check_purchase_eligibility(&rules, &parameters).await.unwrap();
    
    // Should be eligible (under $100,000 limit for CA)
    assert!(result.eligible);
    assert!(result.reasons.is_empty());
}

#[tokio::test]
async fn test_check_purchase_eligibility_exceeds_limit() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool).await;
    
    let rules = service.load_jurisdiction_rules("US", Some("CA")).await.unwrap();
    
    let parameters = serde_json::json!({
        "investment_amount_usd": 150000.0,
        "is_accredited_investor": false,
        "asset_type": "REAL_ESTATE"
    });
    
    let result = service.check_purchase_eligibility(&rules, &parameters).await.unwrap();
    
    // Should not be eligible (exceeds $100,000 limit for CA)
    assert!(!result.eligible);
    assert!(!result.reasons.is_empty());
}

#[tokio::test]
async fn test_check_purchase_eligibility_accredited_investor() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool).await;
    
    let rules = service.load_jurisdiction_rules("US", Some("CA")).await.unwrap();
    
    let parameters = serde_json::json!({
        "investment_amount_usd": 150000.0,
        "is_accredited_investor": true,
        "asset_type": "REAL_ESTATE"
    });
    
    let result = service.check_purchase_eligibility(&rules, &parameters).await.unwrap();
    
    // Should be eligible (accredited investors exempt from limit)
    assert!(result.eligible);
}

#[tokio::test]
async fn test_check_purchase_eligibility_requires_accreditation() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool).await;
    
    let rules = service.load_jurisdiction_rules("US", None).await.unwrap();
    
    let parameters = serde_json::json!({
        "investment_amount_usd": 15000.0,
        "is_accredited_investor": false,
        "asset_type": "REAL_ESTATE"
    });
    
    let result = service.check_purchase_eligibility(&rules, &parameters).await.unwrap();
    
    // Should not be eligible (exceeds $10,000 threshold without accreditation)
    assert!(!result.eligible);
    assert!(result.reasons.iter().any(|r| r.contains("Accredited investor")));
    assert!(result.required_actions.iter().any(|a| a.contains("accredited investor verification")));
}

#[tokio::test]
async fn test_check_transfer_eligibility_within_holding_period() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool).await;
    
    let rules = service.load_jurisdiction_rules("US", Some("NY")).await.unwrap();
    
    let parameters = serde_json::json!({
        "holding_period_days": 180
    });
    
    let result = service.check_transfer_eligibility(&rules, &parameters).await.unwrap();
    
    // Should not be eligible (NY requires 365 days)
    assert!(!result.eligible);
    assert!(result.reasons.iter().any(|r| r.contains("holding period")));
}

#[tokio::test]
async fn test_check_transfer_eligibility_after_holding_period() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool).await;
    
    let rules = service.load_jurisdiction_rules("US", Some("NY")).await.unwrap();
    
    let parameters = serde_json::json!({
        "holding_period_days": 400
    });
    
    let result = service.check_transfer_eligibility(&rules, &parameters).await.unwrap();
    
    // Should be eligible (exceeds 365 day requirement)
    assert!(result.eligible);
}

#[tokio::test]
async fn test_restricted_jurisdiction_blocks_all_actions() {
    let pool = setup_test_db().await;
    let service = create_test_service(pool).await;
    
    let rules = service.load_jurisdiction_rules("CN", None).await.unwrap();
    
    let parameters = serde_json::json!({
        "investment_amount_usd": 1000.0,
        "is_accredited_investor": true,
        "asset_type": "REAL_ESTATE"
    });
    
    let result = service.check_purchase_eligibility(&rules, &parameters).await.unwrap();
    
    // Should not be eligible (restricted jurisdiction)
    assert!(!result.eligible);
}

// Helper function to set up test database
async fn setup_test_db() -> PgPool {
    // In a real test, this would set up a test database
    // For now, we'll use a mock or skip database-dependent tests
    unimplemented!("Test database setup not implemented")
}

#[test]
fn test_determination_method_serialization() {
    let method = DeterminationMethod::IpAddress;
    let json = serde_json::to_string(&method).unwrap();
    assert!(json.contains("IpAddress"));
    
    let method = DeterminationMethod::KycData;
    let json = serde_json::to_string(&method).unwrap();
    assert!(json.contains("KycData"));
}

#[test]
fn test_eligibility_result_serialization() {
    let result = EligibilityResult {
        eligible: false,
        reasons: vec!["Test reason".to_string()],
        required_actions: vec!["Test action".to_string()],
    };
    
    let json = serde_json::to_string(&result).unwrap();
    assert!(json.contains("eligible"));
    assert!(json.contains("Test reason"));
    assert!(json.contains("Test action"));
}

#[test]
fn test_jurisdiction_serialization() {
    let jurisdiction = Jurisdiction {
        country: "US".to_string(),
        state: Some("CA".to_string()),
        rules: vec![],
        determination_method: DeterminationMethod::IpAddress,
    };
    
    let json = serde_json::to_string(&jurisdiction).unwrap();
    assert!(json.contains("US"));
    assert!(json.contains("CA"));
}
