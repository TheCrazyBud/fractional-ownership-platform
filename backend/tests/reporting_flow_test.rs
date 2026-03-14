// Reporting Flow Integration Test
// Tests the complete beneficial ownership reporting workflow
// Requirements: 4.6 - Integration tests for critical flows
// Requirements: 8.1-8.7 - Beneficial ownership reporting system

use chrono::{NaiveDate, Utc};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::PgPool;
use uuid::Uuid;

/// Test data structures
#[derive(Debug, Clone)]
struct TestSPV {
    id: Uuid,
    name: String,
    asset_id: Uuid,
}

#[derive(Debug, Clone)]
struct TestOwnership {
    id: Uuid,
    spv_id: Uuid,
    user_id: Uuid,
    ownership_percentage: Decimal,
}

#[derive(Debug, Clone)]
struct TestBeneficialOwner {
    id: Uuid,
    spv_id: Uuid,
    user_id: Option<Uuid>,
    ownership_percentage: Decimal,
    has_substantial_control: bool,
}

#[derive(Debug, Clone)]
struct TestBOIReport {
    id: Uuid,
    spv_id: Uuid,
    report_type: String,
    status: String,
}

/// Integration test for complete reporting flow
/// 
/// Flow:
/// 1. Create SPV with initial ownership
/// 2. Detect beneficial owners (>25% or substantial control)
/// 3. Generate BOI report
/// 4. Submit to FinCEN (mocked)
/// 5. Detect ownership change
/// 6. Generate updated BOI report
#[tokio::test]
async fn test_complete_reporting_flow() {
    let pool = create_test_pool().await;
    
    // Step 1: Create SPV with initial ownership
    let asset_id = Uuid::new_v4();
    let spv = create_test_spv(&pool, "Miami Condo SPV", asset_id).await;
    
    let user1_id = Uuid::new_v4();
    let user2_id = Uuid::new_v4();
    let user3_id = Uuid::new_v4();
    
    // Create ownership: user1 (40%), user2 (35%), user3 (25%)
    create_ownership(&pool, spv.id, user1_id, dec!(40.0)).await;
    create_ownership(&pool, spv.id, user2_id, dec!(35.0)).await;
    create_ownership(&pool, spv.id, user3_id, dec!(25.0)).await;
    
    // Step 2: Identify beneficial owners
    let beneficial_owners = identify_beneficial_owners(&pool, spv.id).await;
    assert_eq!(beneficial_owners.len(), 3, "All three owners should be identified as beneficial owners");
    
    // Verify each owner is correctly identified
    assert!(beneficial_owners.iter().any(|o| o.user_id == Some(user1_id) && o.ownership_percentage == dec!(40.0)));
    assert!(beneficial_owners.iter().any(|o| o.user_id == Some(user2_id) && o.ownership_percentage == dec!(35.0)));
    assert!(beneficial_owners.iter().any(|o| o.user_id == Some(user3_id) && o.ownership_percentage == dec!(25.0)));
    
    // Step 3: Generate initial BOI report
    let boi_report = generate_boi_report(&pool, spv.id, "INITIAL").await;
    assert_eq!(boi_report.report_type, "INITIAL");
    assert_eq!(boi_report.status, "DRAFT");
    
    // Step 4: Mock FinCEN filing
    let confirmation_number = mock_fincen_filing(&pool, boi_report.id).await;
    assert!(!confirmation_number.is_empty(), "Should receive confirmation number");
    
    // Verify report status updated
    let updated_report = get_boi_report(&pool, boi_report.id).await;
    assert_eq!(updated_report.status, "SUBMITTED");
    
    // Step 5: Simulate ownership change (user3 sells to user4)
    let user4_id = Uuid::new_v4();
    update_ownership(&pool, spv.id, user3_id, dec!(0.0)).await;
    create_ownership(&pool, spv.id, user4_id, dec!(25.0)).await;
    
    // Step 6: Detect ownership change
    let ownership_changed = detect_ownership_change(&pool, spv.id).await;
    assert!(ownership_changed, "Should detect ownership change");
    
    // Step 7: Generate updated BOI report
    let updated_boi_report = generate_boi_report(&pool, spv.id, "UPDATE").await;
    assert_eq!(updated_boi_report.report_type, "UPDATE");
    
    // Verify new beneficial owners
    let new_beneficial_owners = identify_beneficial_owners(&pool, spv.id).await;
    assert_eq!(new_beneficial_owners.len(), 3);
    assert!(new_beneficial_owners.iter().any(|o| o.user_id == Some(user4_id)));
    assert!(!new_beneficial_owners.iter().any(|o| o.user_id == Some(user3_id)));
    
    // Cleanup
    cleanup_test_data(&pool, spv.id, asset_id).await;
}

/// Test beneficial owner identification with 25% threshold
#[tokio::test]
async fn test_beneficial_owner_25_percent_threshold() {
    let pool = create_test_pool().await;
    
    let asset_id = Uuid::new_v4();
    let spv = create_test_spv(&pool, "Test SPV", asset_id).await;
    
    let user1_id = Uuid::new_v4();
    let user2_id = Uuid::new_v4();
    let user3_id = Uuid::new_v4();
    let user4_id = Uuid::new_v4();
    
    // Create ownership: user1 (30%), user2 (25%), user3 (24.9%), user4 (20.1%)
    create_ownership(&pool, spv.id, user1_id, dec!(30.0)).await;
    create_ownership(&pool, spv.id, user2_id, dec!(25.0)).await;
    create_ownership(&pool, spv.id, user3_id, dec!(24.9)).await;
    create_ownership(&pool, spv.id, user4_id, dec!(20.1)).await;
    
    // Identify beneficial owners
    let beneficial_owners = identify_beneficial_owners(&pool, spv.id).await;
    
    // Should identify user1 (30%) and user2 (25%), but not user3 (24.9%) or user4 (20.1%)
    assert_eq!(beneficial_owners.len(), 2, "Only owners with >=25% should be identified");
    assert!(beneficial_owners.iter().any(|o| o.user_id == Some(user1_id)));
    assert!(beneficial_owners.iter().any(|o| o.user_id == Some(user2_id)));
    assert!(!beneficial_owners.iter().any(|o| o.user_id == Some(user3_id)));
    assert!(!beneficial_owners.iter().any(|o| o.user_id == Some(user4_id)));
    
    cleanup_test_data(&pool, spv.id, asset_id).await;
}

/// Test beneficial owner identification with substantial control
#[tokio::test]
async fn test_beneficial_owner_substantial_control() {
    let pool = create_test_pool().await;
    
    let asset_id = Uuid::new_v4();
    let spv = create_test_spv(&pool, "Test SPV", asset_id).await;
    
    let user1_id = Uuid::new_v4();
    let user2_id = Uuid::new_v4();
    let user3_id = Uuid::new_v4();
    
    // Create ownership: user1 (30%), user2 (20% with control), user3 (50%)
    create_ownership(&pool, spv.id, user1_id, dec!(30.0)).await;
    create_ownership_with_control(&pool, spv.id, user2_id, dec!(20.0), true, "Managing member").await;
    create_ownership(&pool, spv.id, user3_id, dec!(50.0)).await;
    
    // Identify beneficial owners
    let beneficial_owners = identify_beneficial_owners(&pool, spv.id).await;
    
    // Should identify all three: user1 (>=25%), user2 (substantial control), user3 (>=25%)
    assert_eq!(beneficial_owners.len(), 3);
    assert!(beneficial_owners.iter().any(|o| o.user_id == Some(user1_id)));
    assert!(beneficial_owners.iter().any(|o| o.user_id == Some(user2_id) && o.has_substantial_control));
    assert!(beneficial_owners.iter().any(|o| o.user_id == Some(user3_id)));
    
    cleanup_test_data(&pool, spv.id, asset_id).await;
}

/// Test BOI report data completeness
#[tokio::test]
async fn test_boi_report_data_completeness() {
    let pool = create_test_pool().await;
    
    let asset_id = Uuid::new_v4();
    let spv = create_test_spv(&pool, "Test SPV", asset_id).await;
    
    let user_id = Uuid::new_v4();
    create_ownership(&pool, spv.id, user_id, dec!(100.0)).await;
    
    // Create beneficial owner with complete data
    create_beneficial_owner_complete(&pool, spv.id, user_id).await;
    
    // Generate BOI report
    let boi_report = generate_boi_report(&pool, spv.id, "INITIAL").await;
    
    // Verify report contains all required data
    let report_data = get_boi_report_data(&pool, boi_report.id).await;
    
    // Verify required fields are present
    assert!(report_data.get("company_name").is_some());
    assert!(report_data.get("beneficial_owners").is_some());
    
    let beneficial_owners = report_data.get("beneficial_owners")
        .and_then(|v| v.as_array())
        .expect("Should have beneficial owners array");
    
    assert_eq!(beneficial_owners.len(), 1);
    
    let owner = &beneficial_owners[0];
    assert!(owner.get("full_name").is_some());
    assert!(owner.get("date_of_birth").is_some());
    assert!(owner.get("address").is_some());
    assert!(owner.get("identification").is_some());
    
    cleanup_test_data(&pool, spv.id, asset_id).await;
}

/// Test ownership change detection
#[tokio::test]
async fn test_ownership_change_detection() {
    let pool = create_test_pool().await;
    
    let asset_id = Uuid::new_v4();
    let spv = create_test_spv(&pool, "Test SPV", asset_id).await;
    
    let user1_id = Uuid::new_v4();
    let user2_id = Uuid::new_v4();
    
    // Initial ownership
    create_ownership(&pool, spv.id, user1_id, dec!(60.0)).await;
    create_ownership(&pool, spv.id, user2_id, dec!(40.0)).await;
    
    // Generate initial report
    let initial_report = generate_boi_report(&pool, spv.id, "INITIAL").await;
    mock_fincen_filing(&pool, initial_report.id).await;
    
    // No change yet
    let changed = detect_ownership_change(&pool, spv.id).await;
    assert!(!changed, "Should not detect change immediately after filing");
    
    // Change ownership (user1 sells 20% to user2)
    update_ownership(&pool, spv.id, user1_id, dec!(40.0)).await;
    update_ownership(&pool, spv.id, user2_id, dec!(60.0)).await;
    
    // Should detect change
    let changed = detect_ownership_change(&pool, spv.id).await;
    assert!(changed, "Should detect ownership change");
    
    cleanup_test_data(&pool, spv.id, asset_id).await;
}

/// Test BOI report types (INITIAL, UPDATE, CORRECTION)
#[tokio::test]
async fn test_boi_report_types() {
    let pool = create_test_pool().await;
    
    let asset_id = Uuid::new_v4();
    let spv = create_test_spv(&pool, "Test SPV", asset_id).await;
    
    let user_id = Uuid::new_v4();
    create_ownership(&pool, spv.id, user_id, dec!(100.0)).await;
    
    // Generate initial report
    let initial_report = generate_boi_report(&pool, spv.id, "INITIAL").await;
    assert_eq!(initial_report.report_type, "INITIAL");
    mock_fincen_filing(&pool, initial_report.id).await;
    
    // Generate update report
    let update_report = generate_boi_report(&pool, spv.id, "UPDATE").await;
    assert_eq!(update_report.report_type, "UPDATE");
    
    // Generate correction report
    let correction_report = generate_boi_report(&pool, spv.id, "CORRECTION").await;
    assert_eq!(correction_report.report_type, "CORRECTION");
    
    // Verify all reports exist
    let all_reports = get_all_boi_reports(&pool, spv.id).await;
    assert_eq!(all_reports.len(), 3);
    
    cleanup_test_data(&pool, spv.id, asset_id).await;
}

/// Test multiple ownership changes requiring updates
#[tokio::test]
async fn test_multiple_ownership_changes() {
    let pool = create_test_pool().await;
    
    let asset_id = Uuid::new_v4();
    let spv = create_test_spv(&pool, "Test SPV", asset_id).await;
    
    let user1_id = Uuid::new_v4();
    let user2_id = Uuid::new_v4();
    let user3_id = Uuid::new_v4();
    
    // Initial ownership
    create_ownership(&pool, spv.id, user1_id, dec!(50.0)).await;
    create_ownership(&pool, spv.id, user2_id, dec!(50.0)).await;
    
    // Generate and file initial report
    let initial_report = generate_boi_report(&pool, spv.id, "INITIAL").await;
    mock_fincen_filing(&pool, initial_report.id).await;
    
    // First change: user3 buys 25% from user1
    update_ownership(&pool, spv.id, user1_id, dec!(25.0)).await;
    create_ownership(&pool, spv.id, user3_id, dec!(25.0)).await;
    
    let changed = detect_ownership_change(&pool, spv.id).await;
    assert!(changed);
    
    let update1_report = generate_boi_report(&pool, spv.id, "UPDATE").await;
    mock_fincen_filing(&pool, update1_report.id).await;
    
    // Second change: user3 buys another 10% from user2
    update_ownership(&pool, spv.id, user2_id, dec!(40.0)).await;
    update_ownership(&pool, spv.id, user3_id, dec!(35.0)).await;
    
    let changed = detect_ownership_change(&pool, spv.id).await;
    assert!(changed);
    
    let update2_report = generate_boi_report(&pool, spv.id, "UPDATE").await;
    
    // Verify all reports exist
    let all_reports = get_all_boi_reports(&pool, spv.id).await;
    assert_eq!(all_reports.len(), 3); // INITIAL + 2 UPDATEs
    
    cleanup_test_data(&pool, spv.id, asset_id).await;
}

// Helper functions

async fn create_test_spv(pool: &PgPool, name: &str, asset_id: Uuid) -> TestSPV {
    let spv_id = Uuid::new_v4();
    
    sqlx::query(
        "INSERT INTO spvs (id, asset_id, name, legal_name, jurisdiction, status, created_at)
         VALUES ($1, $2, $3, $4, 'Delaware', 'active', NOW())"
    )
    .bind(spv_id)
    .bind(asset_id)
    .bind(name)
    .bind(format!("{} LLC", name))
    .execute(pool)
    .await
    .expect("Failed to create test SPV");
    
    TestSPV {
        id: spv_id,
        name: name.to_string(),
        asset_id,
    }
}

async fn create_ownership(pool: &PgPool, spv_id: Uuid, user_id: Uuid, percentage: Decimal) {
    let ownership_id = Uuid::new_v4();
    
    sqlx::query(
        "INSERT INTO ownerships (id, spv_id, user_id, ownership_percentage, acquired_at, created_at)
         VALUES ($1, $2, $3, $4, NOW(), NOW())"
    )
    .bind(ownership_id)
    .bind(spv_id)
    .bind(user_id)
    .bind(percentage)
    .execute(pool)
    .await
    .expect("Failed to create ownership");
}

async fn create_ownership_with_control(
    pool: &PgPool,
    spv_id: Uuid,
    user_id: Uuid,
    percentage: Decimal,
    has_control: bool,
    control_description: &str,
) {
    let ownership_id = Uuid::new_v4();
    
    sqlx::query(
        "INSERT INTO ownerships (id, spv_id, user_id, ownership_percentage, 
         has_substantial_control, control_description, acquired_at, created_at)
         VALUES ($1, $2, $3, $4, $5, $6, NOW(), NOW())"
    )
    .bind(ownership_id)
    .bind(spv_id)
    .bind(user_id)
    .bind(percentage)
    .bind(has_control)
    .bind(control_description)
    .execute(pool)
    .await
    .expect("Failed to create ownership with control");
}

async fn update_ownership(pool: &PgPool, spv_id: Uuid, user_id: Uuid, new_percentage: Decimal) {
    if new_percentage == dec!(0.0) {
        // Delete ownership if percentage is 0
        sqlx::query(
            "DELETE FROM ownerships WHERE spv_id = $1 AND user_id = $2"
        )
        .bind(spv_id)
        .bind(user_id)
        .execute(pool)
        .await
        .expect("Failed to delete ownership");
    } else {
        sqlx::query(
            "UPDATE ownerships SET ownership_percentage = $1, updated_at = NOW()
             WHERE spv_id = $2 AND user_id = $3"
        )
        .bind(new_percentage)
        .bind(spv_id)
        .bind(user_id)
        .execute(pool)
        .await
        .expect("Failed to update ownership");
    }
}

async fn identify_beneficial_owners(pool: &PgPool, spv_id: Uuid) -> Vec<TestBeneficialOwner> {
    // Query ownerships and identify beneficial owners (>=25% or substantial control)
    let ownerships: Vec<(Uuid, Option<Uuid>, Decimal, Option<bool>)> = sqlx::query_as(
        "SELECT id, user_id, ownership_percentage, has_substantial_control 
         FROM ownerships 
         WHERE spv_id = $1"
    )
    .bind(spv_id)
    .fetch_all(pool)
    .await
    .expect("Failed to get ownerships");
    
    let mut beneficial_owners = Vec::new();
    
    for (id, user_id, percentage, has_control) in ownerships {
        let has_substantial_control = has_control.unwrap_or(false);
        
        // Identify as beneficial owner if >=25% OR has substantial control
        if percentage >= dec!(25.0) || has_substantial_control {
            beneficial_owners.push(TestBeneficialOwner {
                id,
                spv_id,
                user_id,
                ownership_percentage: percentage,
                has_substantial_control,
            });
        }
    }
    
    beneficial_owners
}

async fn generate_boi_report(pool: &PgPool, spv_id: Uuid, report_type: &str) -> TestBOIReport {
    let report_id = Uuid::new_v4();
    
    // Get beneficial owners
    let beneficial_owners = identify_beneficial_owners(pool, spv_id).await;
    
    // Build report data
    let report_data = serde_json::json!({
        "report_type": report_type,
        "spv_id": spv_id,
        "company_name": "Test SPV LLC",
        "filing_date": Utc::now(),
        "beneficial_owners": beneficial_owners.iter().map(|o| {
            serde_json::json!({
                "user_id": o.user_id,
                "ownership_percentage": o.ownership_percentage,
                "has_substantial_control": o.has_substantial_control,
            })
        }).collect::<Vec<_>>(),
    });
    
    sqlx::query(
        "INSERT INTO boi_reports (id, spv_id, report_type, status, report_data, created_at)
         VALUES ($1, $2, $3, 'DRAFT', $4, NOW())"
    )
    .bind(report_id)
    .bind(spv_id)
    .bind(report_type)
    .bind(report_data)
    .execute(pool)
    .await
    .expect("Failed to create BOI report");
    
    TestBOIReport {
        id: report_id,
        spv_id,
        report_type: report_type.to_string(),
        status: "DRAFT".to_string(),
    }
}

async fn mock_fincen_filing(pool: &PgPool, report_id: Uuid) -> String {
    // Mock FinCEN filing - in production this would call FinCENClient
    let confirmation_number = format!("FINCEN-{}-{}", 
        Utc::now().format("%Y%m%d"),
        rand::random::<u32>() % 1000000
    );
    
    // Update report with filing info
    let submission_response = serde_json::json!({
        "confirmation_number": confirmation_number,
        "filed_at": Utc::now(),
        "status": "ACCEPTED",
    });
    
    sqlx::query(
        "UPDATE boi_reports 
         SET fincen_id = $1, confirmation_number = $2, submission_response = $3, 
             status = 'SUBMITTED', filing_date = NOW()
         WHERE id = $4"
    )
    .bind(&confirmation_number)
    .bind(&confirmation_number)
    .bind(submission_response)
    .bind(report_id)
    .execute(pool)
    .await
    .expect("Failed to update BOI report with filing info");
    
    confirmation_number
}

async fn get_boi_report(pool: &PgPool, report_id: Uuid) -> TestBOIReport {
    let report: (Uuid, String, String) = sqlx::query_as(
        "SELECT spv_id, report_type, status FROM boi_reports WHERE id = $1"
    )
    .bind(report_id)
    .fetch_one(pool)
    .await
    .expect("Failed to get BOI report");
    
    TestBOIReport {
        id: report_id,
        spv_id: report.0,
        report_type: report.1,
        status: report.2,
    }
}

async fn get_boi_report_data(pool: &PgPool, report_id: Uuid) -> serde_json::Value {
    let data: (serde_json::Value,) = sqlx::query_as(
        "SELECT report_data FROM boi_reports WHERE id = $1"
    )
    .bind(report_id)
    .fetch_one(pool)
    .await
    .expect("Failed to get BOI report data");
    
    data.0
}

async fn get_all_boi_reports(pool: &PgPool, spv_id: Uuid) -> Vec<TestBOIReport> {
    let reports: Vec<(Uuid, String, String)> = sqlx::query_as(
        "SELECT id, report_type, status FROM boi_reports WHERE spv_id = $1 ORDER BY created_at"
    )
    .bind(spv_id)
    .fetch_all(pool)
    .await
    .expect("Failed to get BOI reports");
    
    reports.into_iter().map(|(id, report_type, status)| {
        TestBOIReport {
            id,
            spv_id,
            report_type,
            status,
        }
    }).collect()
}

async fn detect_ownership_change(pool: &PgPool, spv_id: Uuid) -> bool {
    // Get the last filed BOI report
    let last_report: Option<(serde_json::Value,)> = sqlx::query_as(
        "SELECT report_data FROM boi_reports 
         WHERE spv_id = $1 AND status = 'SUBMITTED'
         ORDER BY filing_date DESC LIMIT 1"
    )
    .bind(spv_id)
    .fetch_optional(pool)
    .await
    .expect("Failed to get last BOI report");
    
    if last_report.is_none() {
        return false; // No previous report to compare
    }
    
    let last_report_data = last_report.unwrap().0;
    let last_beneficial_owners = last_report_data.get("beneficial_owners")
        .and_then(|v| v.as_array())
        .expect("Should have beneficial owners");
    
    // Get current beneficial owners
    let current_beneficial_owners = identify_beneficial_owners(pool, spv_id).await;
    
    // Compare counts
    if last_beneficial_owners.len() != current_beneficial_owners.len() {
        return true;
    }
    
    // Compare ownership percentages
    for last_owner in last_beneficial_owners {
        let last_user_id = last_owner.get("user_id")
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok());
        let last_percentage = last_owner.get("ownership_percentage")
            .and_then(|v| v.as_f64())
            .map(Decimal::from_f64_retain)
            .and_then(|r| r.ok());
        
        if let (Some(user_id), Some(percentage)) = (last_user_id, last_percentage) {
            let current_owner = current_beneficial_owners.iter()
                .find(|o| o.user_id == Some(user_id));
            
            match current_owner {
                None => return true, // Owner no longer exists
                Some(owner) => {
                    if owner.ownership_percentage != percentage {
                        return true; // Ownership percentage changed
                    }
                }
            }
        }
    }
    
    false
}

async fn create_beneficial_owner_complete(pool: &PgPool, spv_id: Uuid, user_id: Uuid) {
    let beneficial_owner_id = Uuid::new_v4();
    
    sqlx::query(
        "INSERT INTO beneficial_owners 
         (id, spv_id, user_id, ownership_percentage, has_substantial_control,
          full_name, date_of_birth, address_line1, city, state, postal_code, country,
          id_type, id_number, id_issuing_jurisdiction, created_at)
         VALUES ($1, $2, $3, 100.0, false, 'John Doe', '1980-01-01', 
                 '123 Main St', 'Miami', 'FL', '33101', 'US',
                 'DRIVERS_LICENSE', 'DL123456', 'FL', NOW())"
    )
    .bind(beneficial_owner_id)
    .bind(spv_id)
    .bind(user_id)
    .execute(pool)
    .await
    .expect("Failed to create beneficial owner");
}

async fn cleanup_test_data(pool: &PgPool, spv_id: Uuid, asset_id: Uuid) {
    // Delete in reverse order of dependencies
    sqlx::query("DELETE FROM boi_reports WHERE spv_id = $1")
        .bind(spv_id)
        .execute(pool)
        .await
        .ok();
    
    sqlx::query("DELETE FROM beneficial_owners WHERE spv_id = $1")
        .bind(spv_id)
        .execute(pool)
        .await
        .ok();
    
    sqlx::query("DELETE FROM ownerships WHERE spv_id = $1")
        .bind(spv_id)
        .execute(pool)
        .await
        .ok();
    
    sqlx::query("DELETE FROM spvs WHERE id = $1")
        .bind(spv_id)
        .execute(pool)
        .await
        .ok();
    
    if asset_id != Uuid::nil() {
        sqlx::query("DELETE FROM assets WHERE id = $1")
            .bind(asset_id)
            .execute(pool)
            .await
            .ok();
    }
}

async fn create_test_pool() -> PgPool {
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://localhost/test".to_string());
    
    PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to test database")
}
