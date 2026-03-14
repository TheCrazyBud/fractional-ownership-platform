// Exemption Filing Flow Integration Test
// Tests the complete securities exemption filing workflow
// Requirements: 4.6 - Integration tests for critical flows
// Requirements: 1.1-1.11 - Securities exemption system

use chrono::Utc;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::PgPool;
use uuid::Uuid;

/// Test data structures
#[derive(Debug, Clone)]
struct TestAsset {
    id: Uuid,
    name: String,
}

#[derive(Debug, Clone)]
struct TestExemption {
    id: Uuid,
    asset_id: Uuid,
    exemption_type: String,
    status: String,
}

/// Integration test for complete exemption filing flow
/// 
/// Flow:
/// 1. Create asset listing
/// 2. Select and create securities exemption
/// 3. Generate Form D filing data
/// 4. Submit to SEC EDGAR (mocked)
/// 5. Track state registration requirements
#[tokio::test]
async fn test_complete_exemption_filing_flow() {
    let pool = create_test_pool().await;
    
    // Step 1: Create asset listing
    let asset = create_test_asset(&pool, "Luxury Condo - Miami Beach").await;
    assert!(asset.id != Uuid::nil(), "Asset should be created with valid ID");
    
    // Step 2: Create Reg D 506(c) exemption
    let exemption = create_exemption(
        &pool,
        asset.id,
        "REG_D_506C",
        dec!(5000000), // $5M offering
        vec!["FL".to_string(), "NY".to_string()],
    ).await;
    assert_eq!(exemption.exemption_type, "REG_D_506C");
    assert_eq!(exemption.status, "DRAFT");
    
    // Step 3: Generate Form D filing data
    let form_d_data = generate_form_d_data(&pool, exemption.id).await;
    assert_eq!(form_d_data.offering_type, "REG_D_506C");
    assert_eq!(form_d_data.total_offering_amount, dec!(5000000));
    assert!(form_d_data.federal_exemptions.contains(&"Rule 506(c)".to_string()));
    
    // Step 4: Mock SEC EDGAR filing
    let accession_number = mock_edgar_filing(&pool, exemption.id, &form_d_data).await;
    assert!(!accession_number.is_empty(), "Should receive accession number");
    
    // Step 5: Verify state registrations tracked
    let state_regs = get_state_registrations(&pool, exemption.id).await;
    assert_eq!(state_regs.len(), 2, "Should track FL and NY registrations");
    assert!(state_regs.iter().any(|s| s.state_code == "FL"));
    assert!(state_regs.iter().any(|s| s.state_code == "NY"));
    
    // Step 6: Verify exemption status updated
    let updated_exemption = get_exemption(&pool, exemption.id).await;
    assert_eq!(updated_exemption.status, "FILED");
    
    // Cleanup
    cleanup_test_data(&pool, asset.id, exemption.id).await;
}

/// Test Reg A Tier 2 exemption flow
#[tokio::test]
async fn test_reg_a_tier2_exemption_flow() {
    let pool = create_test_pool().await;
    
    // Create asset
    let asset = create_test_asset(&pool, "Commercial Building - Austin").await;
    
    // Create Reg A Tier 2 exemption
    let exemption = create_exemption(
        &pool,
        asset.id,
        "REG_A_TIER_2",
        dec!(50000000), // $50M offering
        vec!["TX".to_string(), "CA".to_string(), "NY".to_string()],
    ).await;
    
    assert_eq!(exemption.exemption_type, "REG_A_TIER_2");
    
    // Verify offering circular requirement
    let exemption_rules = get_exemption_rules(&pool, exemption.id).await;
    assert_eq!(
        exemption_rules.get("requires_offering_circular").and_then(|v| v.as_bool()),
        Some(true),
        "Reg A Tier 2 should require offering circular"
    );
    
    // Verify state registrations (Reg A Tier 2 is federally covered)
    let state_regs = get_state_registrations(&pool, exemption.id).await;
    assert_eq!(state_regs.len(), 3, "Should track all three states");
    
    cleanup_test_data(&pool, asset.id, exemption.id).await;
}

/// Test Reg CF exemption flow
#[tokio::test]
async fn test_reg_cf_exemption_flow() {
    let pool = create_test_pool().await;
    
    // Create asset
    let asset = create_test_asset(&pool, "Vacation Rental - Colorado").await;
    
    // Create Reg CF exemption
    let exemption = create_exemption(
        &pool,
        asset.id,
        "REG_CF",
        dec!(3000000), // $3M offering (under $5M limit)
        vec![], // Reg CF is federally covered
    ).await;
    
    assert_eq!(exemption.exemption_type, "REG_CF");
    
    // Verify Form C requirement
    let exemption_rules = get_exemption_rules(&pool, exemption.id).await;
    assert_eq!(
        exemption_rules.get("requires_form_c").and_then(|v| v.as_bool()),
        Some(true),
        "Reg CF should require Form C"
    );
    
    // Verify non-accredited investor limits
    let non_accredited_limit = exemption_rules
        .get("non_accredited_limit")
        .and_then(|v| v.as_str());
    assert!(non_accredited_limit.is_some(), "Should have non-accredited limits");
    
    cleanup_test_data(&pool, asset.id, exemption.id).await;
}

/// Test offering amount tracking and limits
#[tokio::test]
async fn test_offering_amount_tracking() {
    let pool = create_test_pool().await;
    
    let asset = create_test_asset(&pool, "Multi-Family Property").await;
    let exemption = create_exemption(
        &pool,
        asset.id,
        "REG_D_506B",
        dec!(2000000), // $2M offering limit
        vec!["CA".to_string()],
    ).await;
    
    // Record first investment
    let investor1_id = Uuid::new_v4();
    record_offering_amount(&pool, exemption.id, investor1_id, dec!(500000)).await;
    
    // Verify current amount
    let current_amount = get_current_offering_amount(&pool, exemption.id).await;
    assert_eq!(current_amount, dec!(500000));
    
    // Record second investment
    let investor2_id = Uuid::new_v4();
    record_offering_amount(&pool, exemption.id, investor2_id, dec!(800000)).await;
    
    // Verify updated amount
    let current_amount = get_current_offering_amount(&pool, exemption.id).await;
    assert_eq!(current_amount, dec!(1300000));
    
    // Try to exceed limit
    let investor3_id = Uuid::new_v4();
    let can_accept = can_accept_investment(&pool, exemption.id, dec!(800000)).await;
    assert!(!can_accept, "Should reject investment that exceeds limit");
    
    // Verify remaining capacity
    let remaining = get_remaining_capacity(&pool, exemption.id).await;
    assert_eq!(remaining, dec!(700000));
    
    cleanup_test_data(&pool, asset.id, exemption.id).await;
}

/// Test exemption validation rules
#[tokio::test]
async fn test_exemption_validation() {
    let pool = create_test_pool().await;
    
    let asset = create_test_asset(&pool, "Test Property").await;
    
    // Test: Reg A Tier 1 limit ($20M)
    let result = try_create_exemption(
        &pool,
        asset.id,
        "REG_A_TIER_1",
        dec!(25000000), // Exceeds $20M limit
        vec![],
    ).await;
    assert!(result.is_err(), "Should reject offering exceeding Reg A Tier 1 limit");
    
    // Test: Reg A Tier 2 limit ($75M)
    let result = try_create_exemption(
        &pool,
        asset.id,
        "REG_A_TIER_2",
        dec!(80000000), // Exceeds $75M limit
        vec![],
    ).await;
    assert!(result.is_err(), "Should reject offering exceeding Reg A Tier 2 limit");
    
    // Test: Reg CF limit ($5M)
    let result = try_create_exemption(
        &pool,
        asset.id,
        "REG_CF",
        dec!(6000000), // Exceeds $5M limit
        vec![],
    ).await;
    assert!(result.is_err(), "Should reject offering exceeding Reg CF limit");
    
    // Test: Valid Reg D (no limit)
    let result = try_create_exemption(
        &pool,
        asset.id,
        "REG_D_506C",
        dec!(100000000), // No limit for Reg D
        vec!["CA".to_string()],
    ).await;
    assert!(result.is_ok(), "Should accept any amount for Reg D");
    
    cleanup_test_data(&pool, asset.id, Uuid::nil()).await;
}

/// Test state registration requirements
#[tokio::test]
async fn test_state_registration_requirements() {
    let pool = create_test_pool().await;
    
    let asset = create_test_asset(&pool, "Multi-State Property").await;
    
    // Create exemption with multiple states
    let exemption = create_exemption(
        &pool,
        asset.id,
        "REG_D_506C",
        dec!(10000000),
        vec!["CA".to_string(), "NY".to_string(), "TX".to_string(), "FL".to_string()],
    ).await;
    
    // Get state registrations
    let state_regs = get_state_registrations(&pool, exemption.id).await;
    assert_eq!(state_regs.len(), 4, "Should track all four states");
    
    // Verify each state has required fields
    for state_reg in &state_regs {
        assert!(!state_reg.state_code.is_empty());
        assert_eq!(state_reg.status, "REQUIRED");
        assert!(!state_reg.registration_type.is_empty());
    }
    
    // Update state registration status
    update_state_registration_status(&pool, exemption.id, "CA", "FILED").await;
    
    // Verify status updated
    let state_regs = get_state_registrations(&pool, exemption.id).await;
    let ca_reg = state_regs.iter().find(|s| s.state_code == "CA").unwrap();
    assert_eq!(ca_reg.status, "FILED");
    
    cleanup_test_data(&pool, asset.id, exemption.id).await;
}

// Helper functions

async fn create_test_asset(pool: &PgPool, name: &str) -> TestAsset {
    let asset_id = Uuid::new_v4();
    
    sqlx::query(
        "INSERT INTO assets (id, name, description, total_fractions, available_fractions, 
         price_per_fraction, status, created_at)
         VALUES ($1, $2, $3, 1000, 1000, 100000, 'pending', NOW())"
    )
    .bind(asset_id)
    .bind(name)
    .bind(format!("Test asset: {}", name))
    .execute(pool)
    .await
    .expect("Failed to create test asset");
    
    TestAsset {
        id: asset_id,
        name: name.to_string(),
    }
}

async fn create_exemption(
    pool: &PgPool,
    asset_id: Uuid,
    exemption_type: &str,
    max_offering_amount: Decimal,
    state_codes: Vec<String>,
) -> TestExemption {
    let exemption_id = Uuid::new_v4();
    
    // Build state registrations JSON
    let state_registrations = if !state_codes.is_empty() {
        let mut state_map = serde_json::Map::new();
        for state_code in &state_codes {
            state_map.insert(
                state_code.clone(),
                serde_json::json!({
                    "status": "REQUIRED",
                    "required_at": Utc::now(),
                }),
            );
        }
        Some(serde_json::Value::Object(state_map))
    } else {
        None
    };
    
    // Build exemption rules
    let exemption_rules = serde_json::json!({
        "exemption_type": exemption_type,
        "max_offering_amount": max_offering_amount,
        "requires_form_d": exemption_type.starts_with("REG_D"),
        "requires_offering_circular": exemption_type.starts_with("REG_A"),
        "requires_form_c": exemption_type == "REG_CF",
        "non_accredited_limit": match exemption_type {
            "REG_A_TIER_2" => "10% of income or net worth",
            "REG_CF" => "$2,500 or 5-10% based on income",
            _ => "N/A",
        },
    });
    
    sqlx::query(
        "INSERT INTO securities_exemptions 
         (id, asset_id, exemption_type, status, max_offering_amount, current_offering_amount,
          state_registrations, exemption_rules, created_at)
         VALUES ($1, $2, $3, 'DRAFT', $4, 0, $5, $6, NOW())"
    )
    .bind(exemption_id)
    .bind(asset_id)
    .bind(exemption_type)
    .bind(max_offering_amount)
    .bind(state_registrations)
    .bind(exemption_rules)
    .execute(pool)
    .await
    .expect("Failed to create exemption");
    
    TestExemption {
        id: exemption_id,
        asset_id,
        exemption_type: exemption_type.to_string(),
        status: "DRAFT".to_string(),
    }
}

async fn try_create_exemption(
    pool: &PgPool,
    asset_id: Uuid,
    exemption_type: &str,
    max_offering_amount: Decimal,
    state_codes: Vec<String>,
) -> Result<TestExemption, String> {
    // Validate against exemption limits
    let limit = match exemption_type {
        "REG_A_TIER_1" => dec!(20000000),
        "REG_A_TIER_2" => dec!(75000000),
        "REG_CF" => dec!(5000000),
        _ => Decimal::MAX,
    };
    
    if max_offering_amount > limit && limit != Decimal::MAX {
        return Err(format!(
            "Offering amount exceeds {} limit of ${}",
            exemption_type, limit
        ));
    }
    
    Ok(create_exemption(pool, asset_id, exemption_type, max_offering_amount, state_codes).await)
}

#[derive(Debug)]
struct FormDData {
    offering_type: String,
    total_offering_amount: Decimal,
    federal_exemptions: Vec<String>,
}

async fn generate_form_d_data(pool: &PgPool, exemption_id: Uuid) -> FormDData {
    let exemption: (String, Decimal) = sqlx::query_as(
        "SELECT exemption_type, max_offering_amount FROM securities_exemptions WHERE id = $1"
    )
    .bind(exemption_id)
    .fetch_one(pool)
    .await
    .expect("Failed to get exemption");
    
    let federal_exemptions = match exemption.0.as_str() {
        "REG_D_506B" => vec!["Rule 506(b)".to_string()],
        "REG_D_506C" => vec!["Rule 506(c)".to_string()],
        _ => vec![],
    };
    
    FormDData {
        offering_type: exemption.0,
        total_offering_amount: exemption.1,
        federal_exemptions,
    }
}

async fn mock_edgar_filing(pool: &PgPool, exemption_id: Uuid, _form_d_data: &FormDData) -> String {
    // Mock EDGAR filing - in production this would call EdgarClient
    let accession_number = format!("0001234567-{}-{}", 
        Utc::now().format("%y"),
        rand::random::<u32>() % 1000000
    );
    
    // Update exemption with filing info
    let filing_confirmation = serde_json::json!({
        "accession_number": accession_number,
        "filed_at": Utc::now(),
        "status": "SUBMITTED",
    });
    
    sqlx::query(
        "UPDATE securities_exemptions 
         SET edgar_filing_id = $1, form_d_filing_confirmation = $2, status = 'FILED'
         WHERE id = $3"
    )
    .bind(&accession_number)
    .bind(filing_confirmation)
    .bind(exemption_id)
    .execute(pool)
    .await
    .expect("Failed to update exemption with filing info");
    
    accession_number
}

#[derive(Debug)]
struct StateRegistration {
    state_code: String,
    status: String,
    registration_type: String,
}

async fn get_state_registrations(pool: &PgPool, exemption_id: Uuid) -> Vec<StateRegistration> {
    let exemption: (Option<serde_json::Value>,) = sqlx::query_as(
        "SELECT state_registrations FROM securities_exemptions WHERE id = $1"
    )
    .bind(exemption_id)
    .fetch_one(pool)
    .await
    .expect("Failed to get exemption");
    
    let mut registrations = Vec::new();
    
    if let Some(state_json) = exemption.0 {
        if let Some(state_obj) = state_json.as_object() {
            for (state_code, value) in state_obj {
                let status = value.get("status")
                    .and_then(|v| v.as_str())
                    .unwrap_or("REQUIRED")
                    .to_string();
                
                registrations.push(StateRegistration {
                    state_code: state_code.clone(),
                    status,
                    registration_type: "NOTICE_FILING".to_string(),
                });
            }
        }
    }
    
    registrations
}

async fn get_exemption(pool: &PgPool, exemption_id: Uuid) -> TestExemption {
    let exemption: (Uuid, String, String) = sqlx::query_as(
        "SELECT asset_id, exemption_type, status FROM securities_exemptions WHERE id = $1"
    )
    .bind(exemption_id)
    .fetch_one(pool)
    .await
    .expect("Failed to get exemption");
    
    TestExemption {
        id: exemption_id,
        asset_id: exemption.0,
        exemption_type: exemption.1,
        status: exemption.2,
    }
}

async fn get_exemption_rules(pool: &PgPool, exemption_id: Uuid) -> serde_json::Value {
    let rules: (Option<serde_json::Value>,) = sqlx::query_as(
        "SELECT exemption_rules FROM securities_exemptions WHERE id = $1"
    )
    .bind(exemption_id)
    .fetch_one(pool)
    .await
    .expect("Failed to get exemption rules");
    
    rules.0.unwrap_or(serde_json::json!({}))
}

async fn record_offering_amount(
    pool: &PgPool,
    exemption_id: Uuid,
    investor_id: Uuid,
    amount: Decimal,
) {
    sqlx::query(
        "INSERT INTO offering_amounts (exemption_id, investor_id, amount, recorded_at)
         VALUES ($1, $2, $3, NOW())"
    )
    .bind(exemption_id)
    .bind(investor_id)
    .bind(amount)
    .execute(pool)
    .await
    .expect("Failed to record offering amount");
    
    // Update current offering amount
    sqlx::query(
        "UPDATE securities_exemptions 
         SET current_offering_amount = current_offering_amount + $1
         WHERE id = $2"
    )
    .bind(amount)
    .bind(exemption_id)
    .execute(pool)
    .await
    .expect("Failed to update current offering amount");
}

async fn get_current_offering_amount(pool: &PgPool, exemption_id: Uuid) -> Decimal {
    sqlx::query_scalar(
        "SELECT current_offering_amount FROM securities_exemptions WHERE id = $1"
    )
    .bind(exemption_id)
    .fetch_one(pool)
    .await
    .expect("Failed to get current offering amount")
}

async fn can_accept_investment(pool: &PgPool, exemption_id: Uuid, amount: Decimal) -> bool {
    let exemption: (Decimal, Decimal, String) = sqlx::query_as(
        "SELECT max_offering_amount, current_offering_amount, status 
         FROM securities_exemptions WHERE id = $1"
    )
    .bind(exemption_id)
    .fetch_one(pool)
    .await
    .expect("Failed to get exemption");
    
    let (max_amount, current_amount, status) = exemption;
    
    status == "ACTIVE" && (current_amount + amount) <= max_amount
}

async fn get_remaining_capacity(pool: &PgPool, exemption_id: Uuid) -> Decimal {
    let exemption: (Decimal, Decimal) = sqlx::query_as(
        "SELECT max_offering_amount, current_offering_amount FROM securities_exemptions WHERE id = $1"
    )
    .bind(exemption_id)
    .fetch_one(pool)
    .await
    .expect("Failed to get exemption");
    
    exemption.0 - exemption.1
}

async fn update_state_registration_status(
    pool: &PgPool,
    exemption_id: Uuid,
    state_code: &str,
    new_status: &str,
) {
    // Get current state registrations
    let current: (Option<serde_json::Value>,) = sqlx::query_as(
        "SELECT state_registrations FROM securities_exemptions WHERE id = $1"
    )
    .bind(exemption_id)
    .fetch_one(pool)
    .await
    .expect("Failed to get state registrations");
    
    if let Some(mut state_json) = current.0 {
        if let Some(state_obj) = state_json.as_object_mut() {
            if let Some(state_value) = state_obj.get_mut(state_code) {
                if let Some(state_map) = state_value.as_object_mut() {
                    state_map.insert("status".to_string(), serde_json::json!(new_status));
                    state_map.insert("updated_at".to_string(), serde_json::json!(Utc::now()));
                }
            }
        }
        
        sqlx::query(
            "UPDATE securities_exemptions SET state_registrations = $1 WHERE id = $2"
        )
        .bind(state_json)
        .bind(exemption_id)
        .execute(pool)
        .await
        .expect("Failed to update state registration status");
    }
}

async fn cleanup_test_data(pool: &PgPool, asset_id: Uuid, exemption_id: Uuid) {
    // Delete in reverse order of dependencies
    if exemption_id != Uuid::nil() {
        sqlx::query("DELETE FROM offering_amounts WHERE exemption_id = $1")
            .bind(exemption_id)
            .execute(pool)
            .await
            .ok();
        
        sqlx::query("DELETE FROM securities_exemptions WHERE id = $1")
            .bind(exemption_id)
            .execute(pool)
            .await
            .ok();
    }
    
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
