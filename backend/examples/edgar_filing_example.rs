/// Example: Filing Form D with SEC EDGAR
/// 
/// This example demonstrates how to use the EdgarClient to file Form D
/// with the SEC EDGAR system for a Regulation D offering.
/// 
/// Requirements: 1.8

use backend::clients::edgar::EdgarClient;
use backend::models::securities_exemption::FormDFilingData;
use backend::repositories::securities_exemption::SecuritiesExemptionRepository;
use backend::services::securities_exemption::SecuritiesExemptionService;
use rust_decimal_macros::dec;
use sqlx::PgPool;
use uuid::Uuid;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables
    dotenv::dotenv().ok();

    println!("=== SEC EDGAR Form D Filing Example ===\n");

    // 1. Setup database connection
    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");
    
    let pool = PgPool::connect(&database_url).await?;
    println!("✓ Connected to database");

    // 2. Create EDGAR client from environment
    let edgar_client = EdgarClient::from_env()?;
    println!("✓ EDGAR client configured");
    println!("  Base URL: {}", std::env::var("SEC_EDGAR_BASE_URL")
        .unwrap_or_else(|_| "https://efts.sec.gov/api".to_string()));

    // 3. Create securities exemption service with EDGAR integration
    let repository = SecuritiesExemptionRepository::new(pool.clone());
    let service = SecuritiesExemptionService::with_edgar_client(repository, edgar_client);
    println!("✓ Securities exemption service initialized\n");

    // 4. Example: Generate Form D filing data
    println!("--- Step 1: Generate Form D Filing Data ---");
    
    let exemption_id = Uuid::new_v4(); // In practice, this would be from database
    
    let filing_data = FormDFilingData {
        issuer_name: "Example Property Investment SPV LLC".to_string(),
        issuer_address: "123 Main Street, Suite 100, New York, NY 10001".to_string(),
        issuer_phone: "212-555-0100".to_string(),
        issuer_jurisdiction: "Delaware".to_string(),
        issuer_ein: "12-3456789".to_string(),
        offering_type: "REG_D_506C".to_string(),
        total_offering_amount: dec!(5000000.00),
        total_amount_sold: dec!(1250000.00),
        total_remaining: dec!(3750000.00),
        industry_group: "Real Estate Investment".to_string(),
        revenue_range: Some("$1M - $5M".to_string()),
        federal_exemptions: vec!["Rule 506(c)".to_string()],
        state_exemptions: vec![
            "NY - Notice Filing".to_string(),
            "CA - Notice Filing".to_string(),
        ],
    };

    println!("Form D Data:");
    println!("  Issuer: {}", filing_data.issuer_name);
    println!("  Offering Type: {}", filing_data.offering_type);
    println!("  Total Offering: ${}", filing_data.total_offering_amount);
    println!("  Amount Sold: ${}", filing_data.total_amount_sold);
    println!("  Remaining: ${}", filing_data.total_remaining);
    println!();

    // 5. Example: File Form D (commented out to avoid actual filing)
    println!("--- Step 2: File Form D with SEC EDGAR ---");
    println!("NOTE: Actual filing is commented out in this example");
    println!("To file, uncomment the following code:\n");
    
    println!("```rust");
    println!("let accession_number = service.file_form_d(exemption_id, filing_data).await?;");
    println!("println!(\"✓ Form D filed successfully\");");
    println!("println!(\"  Accession Number: {{}}\", accession_number);");
    println!("```\n");

    // Uncomment to actually file:
    // let accession_number = service.file_form_d(exemption_id, filing_data).await?;
    // println!("✓ Form D filed successfully");
    // println!("  Accession Number: {}", accession_number);
    // println!();

    // 6. Example: Check filing status (commented out)
    println!("--- Step 3: Check Filing Status ---");
    println!("NOTE: Status checking is commented out in this example");
    println!("To check status, uncomment the following code:\n");
    
    println!("```rust");
    println!("let status = service.check_filing_status(exemption_id).await?;");
    println!("println!(\"✓ Filing status retrieved\");");
    println!("println!(\"  Status: {{}}\", status);");
    println!("```\n");

    // Uncomment to actually check status:
    // let status = service.check_filing_status(exemption_id).await?;
    // println!("✓ Filing status retrieved");
    // println!("  Status: {}", status);
    // println!();

    // 7. Example workflow explanation
    println!("--- Complete Filing Workflow ---\n");
    println!("1. Create Reg D exemption for asset");
    println!("2. Generate Form D filing data using generate_form_d()");
    println!("3. Submit Form D using file_form_d()");
    println!("   - Returns EDGAR accession number");
    println!("   - Updates exemption status to FILED");
    println!("   - Stores filing confirmation in database");
    println!();
    println!("4. Periodically check status using check_filing_status()");
    println!("   - PENDING: Still processing");
    println!("   - ACCEPTED: Filing accepted, exemption becomes ACTIVE");
    println!("   - REJECTED: Filing rejected, exemption becomes SUSPENDED");
    println!();
    println!("5. Handle acceptance/rejection");
    println!("   - If ACCEPTED: Offering can proceed");
    println!("   - If REJECTED: Review errors and resubmit");
    println!();

    // 8. Configuration requirements
    println!("--- Required Environment Variables ---\n");
    println!("SEC_EDGAR_API_KEY=<your_api_key>");
    println!("SEC_EDGAR_CIK=<your_cik>");
    println!("SEC_EDGAR_BASE_URL=<optional_custom_url>");
    println!();
    println!("For testing, use SEC EDGAR Filing Test System (EFTS):");
    println!("https://efts.sec.gov/api");
    println!();
    println!("For production, use:");
    println!("https://www.sec.gov/cgi-bin/efts");
    println!();

    println!("=== Example Complete ===");

    Ok(())
}
