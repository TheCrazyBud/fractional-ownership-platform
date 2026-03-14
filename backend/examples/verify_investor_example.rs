/// Example demonstrating VerifyInvestor client usage
/// 
/// This example shows how to:
/// 1. Create a VerifyInvestor client
/// 2. Initiate a verification request
/// 3. Check verification status
/// 4. Retrieve verification details
/// 
/// Requirements: 2.5
/// 
/// To run this example:
/// ```
/// export VERIFY_INVESTOR_API_KEY="your_api_key_here"
/// cargo run --example verify_investor_example
/// ```

use backend::clients::verify_investor::{
    UserVerificationData, VerificationAddress, VerificationMethod, VerifyInvestorClient,
};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    println!("=== VerifyInvestor Client Example ===\n");

    // Create client from environment variables
    let client = match VerifyInvestorClient::from_env() {
        Ok(client) => client,
        Err(_) => {
            println!("⚠️  VERIFY_INVESTOR_API_KEY not set in environment");
            println!("   Using test API key for demonstration");
            VerifyInvestorClient::new(
                "test_api_key_12345".to_string(),
                Some("https://sandbox.verifyinvestor.com/v1".to_string()),
            )
        }
    };

    println!("✓ VerifyInvestor client created\n");

    // Example 1: Income Verification
    println!("--- Example 1: Income Verification ---");
    let user_data = UserVerificationData {
        user_id: "user_001".to_string(),
        first_name: "Alice".to_string(),
        last_name: "Johnson".to_string(),
        email: "alice.johnson@example.com".to_string(),
        phone: Some("555-0101".to_string()),
        date_of_birth: "1985-03-15".to_string(),
        ssn_last_four: Some("5678".to_string()),
        address: VerificationAddress {
            street: "456 Oak Avenue".to_string(),
            city: "San Francisco".to_string(),
            state: "CA".to_string(),
            postal_code: "94102".to_string(),
            country: "US".to_string(),
        },
    };

    println!("Initiating income verification for: {} {}", 
        user_data.first_name, user_data.last_name);
    
    // Note: This will fail without a valid API key
    match client
        .initiate_verification(user_data.clone(), VerificationMethod::Income)
        .await
    {
        Ok(verification_id) => {
            println!("✓ Verification initiated: {}", verification_id);
            
            // Check status
            match client.check_verification_status(&verification_id).await {
                Ok(status) => {
                    println!("  Status: {}", status.status);
                    println!("  Created: {}", status.created_at);
                    if let Some(completion) = status.estimated_completion {
                        println!("  Estimated completion: {}", completion);
                    }
                }
                Err(e) => println!("  ⚠️  Status check failed: {}", e),
            }
        }
        Err(e) => {
            println!("⚠️  Verification initiation failed (expected without valid API key)");
            println!("   Error: {}", e);
        }
    }

    println!();

    // Example 2: Net Worth Verification
    println!("--- Example 2: Net Worth Verification ---");
    let user_data_2 = UserVerificationData {
        user_id: "user_002".to_string(),
        first_name: "Bob".to_string(),
        last_name: "Smith".to_string(),
        email: "bob.smith@example.com".to_string(),
        phone: Some("555-0102".to_string()),
        date_of_birth: "1978-07-22".to_string(),
        ssn_last_four: Some("9012".to_string()),
        address: VerificationAddress {
            street: "789 Pine Street".to_string(),
            city: "New York".to_string(),
            state: "NY".to_string(),
            postal_code: "10001".to_string(),
            country: "US".to_string(),
        },
    };

    println!("Initiating net worth verification for: {} {}", 
        user_data_2.first_name, user_data_2.last_name);
    
    match client
        .initiate_verification(user_data_2, VerificationMethod::NetWorth)
        .await
    {
        Ok(verification_id) => {
            println!("✓ Verification initiated: {}", verification_id);
        }
        Err(e) => {
            println!("⚠️  Verification initiation failed (expected without valid API key)");
            println!("   Error: {}", e);
        }
    }

    println!();

    // Example 3: Professional Certification Verification
    println!("--- Example 3: Professional Certification Verification ---");
    let user_data_3 = UserVerificationData {
        user_id: "user_003".to_string(),
        first_name: "Carol".to_string(),
        last_name: "Williams".to_string(),
        email: "carol.williams@example.com".to_string(),
        phone: Some("555-0103".to_string()),
        date_of_birth: "1990-11-08".to_string(),
        ssn_last_four: Some("3456".to_string()),
        address: VerificationAddress {
            street: "321 Elm Drive".to_string(),
            city: "Chicago".to_string(),
            state: "IL".to_string(),
            postal_code: "60601".to_string(),
            country: "US".to_string(),
        },
    };

    println!("Initiating professional certification verification for: {} {}", 
        user_data_3.first_name, user_data_3.last_name);
    
    match client
        .initiate_verification(user_data_3, VerificationMethod::ProfessionalCertification)
        .await
    {
        Ok(verification_id) => {
            println!("✓ Verification initiated: {}", verification_id);
        }
        Err(e) => {
            println!("⚠️  Verification initiation failed (expected without valid API key)");
            println!("   Error: {}", e);
        }
    }

    println!();

    // Example 4: Entity Assets Verification
    println!("--- Example 4: Entity Assets Verification ---");
    let entity_data = UserVerificationData {
        user_id: "entity_001".to_string(),
        first_name: "Investment".to_string(),
        last_name: "Fund LLC".to_string(),
        email: "contact@investmentfund.com".to_string(),
        phone: Some("555-0104".to_string()),
        date_of_birth: "2020-01-01".to_string(), // Entity formation date
        ssn_last_four: None, // Entities use EIN instead
        address: VerificationAddress {
            street: "100 Wall Street".to_string(),
            city: "New York".to_string(),
            state: "NY".to_string(),
            postal_code: "10005".to_string(),
            country: "US".to_string(),
        },
    };

    println!("Initiating entity assets verification for: {} {}", 
        entity_data.first_name, entity_data.last_name);
    
    match client
        .initiate_verification(entity_data, VerificationMethod::EntityAssets)
        .await
    {
        Ok(verification_id) => {
            println!("✓ Verification initiated: {}", verification_id);
        }
        Err(e) => {
            println!("⚠️  Verification initiation failed (expected without valid API key)");
            println!("   Error: {}", e);
        }
    }

    println!();

    // Example 5: Retrieving Verification Details (simulated)
    println!("--- Example 5: Retrieving Verification Details ---");
    println!("Attempting to retrieve details for a completed verification...");
    
    let simulated_verification_id = "ver_abc123xyz";
    match client.get_verification_details(simulated_verification_id).await {
        Ok(result) => {
            println!("✓ Verification result retrieved:");
            println!("  Verification ID: {}", result.verification_id);
            println!("  Status: {}", result.status);
            println!("  Method: {}", result.verification_method);
            println!("  Verified at: {}", result.verified_at);
            println!("  Expires: {}", result.expiration_date);
            
            if let Some(reason) = result.rejection_reason {
                println!("  Rejection reason: {}", reason);
            }
            
            println!("  Details:");
            if let Some(income) = result.details.income_verified {
                println!("    Income verified: {}", income);
            }
            if let Some(net_worth) = result.details.net_worth_verified {
                println!("    Net worth verified: {}", net_worth);
            }
            if let Some(cert) = result.details.certification_verified {
                println!("    Certification verified: {}", cert);
            }
            if let Some(assets) = result.details.entity_assets_verified {
                println!("    Entity assets verified: {}", assets);
            }
            println!("    Source: {}", result.details.verification_source);
            if let Some(score) = result.details.confidence_score {
                println!("    Confidence score: {:.2}", score);
            }
        }
        Err(e) => {
            println!("⚠️  Failed to retrieve verification details (expected without valid API key)");
            println!("   Error: {}", e);
        }
    }

    println!();
    println!("=== Example Complete ===");
    println!();
    println!("Note: To use this client in production:");
    println!("1. Set VERIFY_INVESTOR_API_KEY environment variable");
    println!("2. Optionally set VERIFY_INVESTOR_BASE_URL for custom endpoint");
    println!("3. Handle verification status polling (PENDING -> IN_PROGRESS -> COMPLETED)");
    println!("4. Store verification results with 90-day expiration");
    println!("5. Implement webhook handling for async notifications");

    Ok(())
}
