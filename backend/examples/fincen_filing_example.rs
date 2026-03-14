// FinCEN BOI Filing Example
// Demonstrates how to use the FinCEN client for BOI report submission

use chrono::{NaiveDate, Utc};
use rust_decimal::Decimal;
use std::env;

// Import types from the backend crate
use backend::clients::fincen::FinCENClient;
use backend::models::boi::{
    Address, BeneficialOwnerInfo, BOIReportData, IdentificationDocument, ReportingCompany,
    ReportMetadata,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    env_logger::init();

    println!("FinCEN BOI Filing Example");
    println!("=========================\n");

    // Get FinCEN credentials from environment
    let api_key = env::var("FINCEN_API_KEY").unwrap_or_else(|_| "test_api_key".to_string());
    let base_url = env::var("FINCEN_BASE_URL")
        .unwrap_or_else(|_| "https://bsaefiling.fincen.treas.gov".to_string());

    println!("Connecting to FinCEN at: {}", base_url);

    // Create FinCEN client
    let client = FinCENClient::new(api_key, base_url)?;

    // Create sample BOI report data
    let report_data = create_sample_report();

    println!("\nValidating BOI report data...");
    client.validate_report_data(&report_data)?;
    println!("✓ Report data is valid");

    // Submit BOI report
    println!("\nSubmitting BOI report to FinCEN...");
    match client.submit_boi_report(report_data).await {
        Ok(response) => {
            println!("✓ BOI report submitted successfully!");
            println!("  Confirmation Number: {}", response.confirmation_number);
            println!("  FinCEN ID: {}", response.fincen_id);
            println!("  Submission Date: {}", response.submission_date);
            println!("  Message: {}", response.message);

            // Check submission status
            println!("\nChecking submission status...");
            match client
                .check_submission_status(&response.confirmation_number)
                .await
            {
                Ok(status) => {
                    println!("✓ Submission status retrieved");
                    println!("  Status: {}", status.status);
                    println!("  Status Date: {}", status.status_date);
                    if let Some(msg) = status.message {
                        println!("  Message: {}", msg);
                    }
                }
                Err(e) => {
                    println!("✗ Failed to check status: {}", e);
                }
            }
        }
        Err(e) => {
            println!("✗ Failed to submit BOI report: {}", e);
            return Err(e.into());
        }
    }

    println!("\nExample completed successfully!");

    Ok(())
}

fn create_sample_report() -> BOIReportData {
    BOIReportData {
        reporting_company: ReportingCompany {
            legal_name: "Example Property SPV LLC".to_string(),
            alternate_names: vec!["Example SPV".to_string()],
            tax_id_type: "EIN".to_string(),
            tax_id_number: "12-3456789".to_string(),
            jurisdiction_of_formation: "Delaware".to_string(),
            formation_date: NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(),
            address: Address {
                address_line1: "123 Business Plaza".to_string(),
                address_line2: Some("Suite 400".to_string()),
                city: "Wilmington".to_string(),
                state: "DE".to_string(),
                postal_code: "19801".to_string(),
                country: "US".to_string(),
            },
        },
        beneficial_owners: vec![
            BeneficialOwnerInfo {
                full_name: "John Smith".to_string(),
                date_of_birth: NaiveDate::from_ymd_opt(1975, 3, 15).unwrap(),
                address: Address {
                    address_line1: "456 Residential St".to_string(),
                    address_line2: None,
                    city: "New York".to_string(),
                    state: "NY".to_string(),
                    postal_code: "10001".to_string(),
                    country: "US".to_string(),
                },
                identification: IdentificationDocument {
                    id_type: "DRIVERS_LICENSE".to_string(),
                    id_number: "D1234567".to_string(),
                    issuing_jurisdiction: "New York".to_string(),
                    document_image_url: None,
                },
                ownership_percentage: Some(Decimal::from(35)),
                has_substantial_control: false,
                control_description: None,
            },
            BeneficialOwnerInfo {
                full_name: "Jane Doe".to_string(),
                date_of_birth: NaiveDate::from_ymd_opt(1980, 7, 22).unwrap(),
                address: Address {
                    address_line1: "789 Executive Ave".to_string(),
                    address_line2: Some("Apt 12B".to_string()),
                    city: "San Francisco".to_string(),
                    state: "CA".to_string(),
                    postal_code: "94102".to_string(),
                    country: "US".to_string(),
                },
                identification: IdentificationDocument {
                    id_type: "PASSPORT".to_string(),
                    id_number: "P9876543".to_string(),
                    issuing_jurisdiction: "United States".to_string(),
                    document_image_url: None,
                },
                ownership_percentage: Some(Decimal::from(30)),
                has_substantial_control: true,
                control_description: Some("CEO and Managing Member".to_string()),
            },
        ],
        report_metadata: ReportMetadata {
            report_type: "INITIAL".to_string(),
            filing_date: Utc::now(),
            filer_name: "Platform Compliance Officer".to_string(),
            filer_contact: "compliance@platform.com".to_string(),
        },
    }
}
