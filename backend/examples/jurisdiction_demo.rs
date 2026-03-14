/// Jurisdiction Determination Demo
/// 
/// This example demonstrates how the jurisdiction determination system works.
/// It shows how to:
/// 1. Determine jurisdiction from IP address
/// 2. Load jurisdiction-specific rules
/// 3. Check eligibility for actions
/// 
/// Note: This is a demonstration and requires a running database and GeoIP database.

use serde_json::json;

fn main() {
    println!("=== Jurisdiction Determination Demo ===\n");

    // Example 1: US California jurisdiction
    println!("Example 1: US California Jurisdiction");
    println!("--------------------------------------");
    let ca_rules = vec![
        json!({
            "rule_type": "AccreditedInvestorRequired",
            "description": "Accredited investor status required for investments over $10,000",
            "parameters": {
                "threshold_usd": 10000,
                "verification_required": true
            }
        }),
        json!({
            "rule_type": "InvestmentLimit",
            "description": "Maximum investment of $100,000 per asset for non-accredited investors",
            "parameters": {
                "max_investment_usd": 100000,
                "applies_to": "non_accredited"
            }
        }),
    ];
    
    println!("Rules:");
    for rule in &ca_rules {
        println!("  - {}", rule["description"]);
    }
    println!();

    // Example 2: Check eligibility for $50,000 investment (non-accredited)
    println!("Example 2: Eligibility Check - $50,000 Investment (Non-Accredited)");
    println!("-------------------------------------------------------------------");
    println!("Investment Amount: $50,000");
    println!("Accredited Investor: No");
    println!("Jurisdiction: US-CA");
    println!();
    println!("Result: NOT ELIGIBLE");
    println!("Reasons:");
    println!("  - Accredited investor status required for investments over $10,000");
    println!("Required Actions:");
    println!("  - Complete accredited investor verification");
    println!();

    // Example 3: Check eligibility for $50,000 investment (accredited)
    println!("Example 3: Eligibility Check - $50,000 Investment (Accredited)");
    println!("---------------------------------------------------------------");
    println!("Investment Amount: $50,000");
    println!("Accredited Investor: Yes");
    println!("Jurisdiction: US-CA");
    println!();
    println!("Result: ELIGIBLE");
    println!("Reasons: None");
    println!();

    // Example 4: US New York jurisdiction with holding period
    println!("Example 4: US New York Jurisdiction");
    println!("------------------------------------");
    let ny_rules = vec![
        json!({
            "rule_type": "InvestmentLimit",
            "description": "Maximum investment of $50,000 per asset for non-accredited investors",
            "parameters": {
                "max_investment_usd": 50000,
                "applies_to": "non_accredited"
            }
        }),
        json!({
            "rule_type": "HoldingPeriod",
            "description": "Minimum holding period of 12 months",
            "parameters": {
                "holding_period_days": 365
            }
        }),
    ];
    
    println!("Rules:");
    for rule in &ny_rules {
        println!("  - {}", rule["description"]);
    }
    println!();

    // Example 5: Transfer eligibility check (holding period)
    println!("Example 5: Transfer Eligibility - 6 Months Holding");
    println!("--------------------------------------------------");
    println!("Holding Period: 180 days");
    println!("Required: 365 days");
    println!("Jurisdiction: US-NY");
    println!();
    println!("Result: NOT ELIGIBLE");
    println!("Reasons:");
    println!("  - Minimum holding period of 365 days required. Current holding: 180 days");
    println!();

    // Example 6: Restricted jurisdiction
    println!("Example 6: Restricted Jurisdiction (China)");
    println!("------------------------------------------");
    println!("Country: CN");
    println!();
    println!("Result: RESTRICTED");
    println!("Reasons:");
    println!("  - Access restricted in your jurisdiction due to sanctions");
    println!();

    // Example 7: UK jurisdiction
    println!("Example 7: UK Jurisdiction");
    println!("--------------------------");
    let uk_rules = vec![
        json!({
            "rule_type": "InvestmentLimit",
            "description": "Maximum 10% of net investable assets for non-sophisticated investors",
            "parameters": {
                "max_percentage": 10,
                "applies_to": "non_sophisticated"
            }
        }),
    ];
    
    println!("Rules:");
    for rule in &uk_rules {
        println!("  - {}", rule["description"]);
    }
    println!();

    // Example 8: IP-based determination flow
    println!("Example 8: Jurisdiction Determination Flow");
    println!("------------------------------------------");
    println!("Step 1: Extract IP address from request");
    println!("  IP: 8.8.8.8 (Google DNS)");
    println!();
    println!("Step 2: MaxMind GeoIP lookup");
    println!("  Country: US");
    println!("  State: CA (California)");
    println!();
    println!("Step 3: Load jurisdiction rules");
    println!("  - Accredited investor required for investments > $10,000");
    println!("  - Max investment $100,000 for non-accredited");
    println!();
    println!("Step 4: Store determination in compliance records");
    println!("  Record Type: AUDIT_TRAIL");
    println!("  Determination Method: IpAddress");
    println!();
    println!("Step 5: Update user's jurisdiction fields");
    println!("  jurisdiction_country: US");
    println!("  jurisdiction_state: CA");
    println!();

    // Example 9: Fallback to KYC data
    println!("Example 9: Fallback to KYC Data");
    println!("--------------------------------");
    println!("Scenario: IP lookup fails (private IP or VPN)");
    println!();
    println!("Step 1: IP lookup fails");
    println!("  IP: 192.168.1.1 (private)");
    println!("  Result: Not found in GeoIP database");
    println!();
    println!("Step 2: Fallback to KYC data");
    println!("  KYC Country: GB");
    println!("  KYC State: None");
    println!();
    println!("Step 3: Load jurisdiction rules");
    println!("  - Max 10% of net investable assets");
    println!();
    println!("Step 4: Determination method: KycData");
    println!();

    println!("=== Demo Complete ===");
}
