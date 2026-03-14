use super::*;
use crate::repositories::compliance::ComplianceRepository;
use sqlx::PgPool;

/// Helper to create a test sanctions service
async fn create_test_service(pool: PgPool) -> SanctionsService {
    let compliance_repo = ComplianceRepository::new(pool);
    SanctionsService::new(compliance_repo)
}

#[tokio::test]
async fn test_sanctioned_countries_initialized() {
    // This test doesn't need a database
    let sanctioned_countries = SANCTIONED_COUNTRIES;
    
    assert!(sanctioned_countries.contains(&"KP")); // North Korea
    assert!(sanctioned_countries.contains(&"IR")); // Iran
    assert!(sanctioned_countries.contains(&"SY")); // Syria
    assert!(sanctioned_countries.contains(&"CU")); // Cuba
    assert_eq!(sanctioned_countries.len(), 5);
}

#[tokio::test]
async fn test_parse_csv_format() {
    let csv_content = "ent_num,SDN_Name,SDN_Type,Program,Title,Call_Sign,Vess_type,Tonnage,GRT,Vess_flag,Vess_owner,Remarks\n\
                      12345,\"DOE, John\",Individual,SDGT,,,,,,,\n\
                      67890,\"ACME Corporation\",Entity,IRAN,,,,,,,";
    
    // Create a mock pool (this will fail but shows the structure)
    // In a real test, you'd use a test database
    let pool = PgPool::connect("postgresql://test:test@localhost/test")
        .await
        .expect("Failed to connect to test database");
    
    let service = create_test_service(pool).await;
    
    let result = service.parse_ofac_sdn_csv(csv_content);
    assert!(result.is_ok());
    
    let entries = result.unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].full_name, "DOE, John");
    assert_eq!(entries[0].sdn_type, "Individual");
    assert_eq!(entries[1].full_name, "ACME Corporation");
    assert_eq!(entries[1].sdn_type, "Entity");
}

#[tokio::test]
async fn test_country_sanctions_check() {
    let pool = PgPool::connect("postgresql://test:test@localhost/test")
        .await
        .expect("Failed to connect to test database");
    
    let service = create_test_service(pool).await;
    
    // Test sanctioned countries
    assert!(service.is_country_sanctioned("KP").await); // North Korea
    assert!(service.is_country_sanctioned("IR").await); // Iran
    assert!(service.is_country_sanctioned("SY").await); // Syria
    
    // Test non-sanctioned countries
    assert!(!service.is_country_sanctioned("US").await); // United States
    assert!(!service.is_country_sanctioned("GB").await); // United Kingdom
    assert!(!service.is_country_sanctioned("DE").await); // Germany
}

#[tokio::test]
async fn test_statistics() {
    let pool = PgPool::connect("postgresql://test:test@localhost/test")
        .await
        .expect("Failed to connect to test database");
    
    let service = create_test_service(pool).await;
    
    let stats = service.get_statistics().await;
    
    // Should have at least the sanctioned countries
    assert!(stats.total_countries >= 5);
    
    // Initially, no names or addresses until OFAC list is loaded
    assert_eq!(stats.total_names, 0);
    assert_eq!(stats.total_addresses, 0);
}
