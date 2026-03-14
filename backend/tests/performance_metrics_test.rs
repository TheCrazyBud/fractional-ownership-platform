// Performance Metrics Tests
// Tests for Task 17.3: Implement performance metrics
//
// Requirements:
// - 16.3: Display historical performance charts
// - 16.4: Calculate ROI, yield, and appreciation metrics
//
// Property 70: ROI Calculation
// For any asset in a user's portfolio, the ROI SHALL be calculated as
// ((current value + revenue received - fees paid) - purchase price) / purchase price × 100%

use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use uuid::Uuid;

// Import the PortfolioAsset model
use backend::models::ownership::PortfolioAsset;

/// Helper function to create a test portfolio asset
fn create_test_asset(
    current_value: Decimal,
    purchase_price: Decimal,
    revenue: Decimal,
    fees: Decimal,
) -> PortfolioAsset {
    PortfolioAsset {
        asset_id: Uuid::new_v4(),
        asset_title: "Test Asset".to_string(),
        fraction_count: 10,
        ownership_percentage: dec!(10.0),
        current_value_usd: current_value,
        purchase_price_usd: purchase_price,
        revenue_received: revenue,
        fees_paid: fees,
        roi_percentage: None,
        yield_percentage: None,
        appreciation_percentage: None,
        total_return_usd: None,
    }
}

#[test]
fn test_calculate_roi_with_profit() {
    // Asset purchased for $100,000, now worth $120,000
    // Revenue: $5,000, Fees: $1,000
    // Expected ROI: ((120,000 + 5,000 - 1,000) - 100,000) / 100,000 × 100 = 24%
    let asset = create_test_asset(
        dec!(120000.00),
        dec!(100000.00),
        dec!(5000.00),
        dec!(1000.00),
    );

    let roi = asset.calculate_roi().expect("ROI should be calculated");
    assert_eq!(roi, dec!(24.00));
}

#[test]
fn test_calculate_roi_with_loss() {
    // Asset purchased for $100,000, now worth $80,000
    // Revenue: $2,000, Fees: $1,000
    // Expected ROI: ((80,000 + 2,000 - 1,000) - 100,000) / 100,000 × 100 = -19%
    let asset = create_test_asset(
        dec!(80000.00),
        dec!(100000.00),
        dec!(2000.00),
        dec!(1000.00),
    );

    let roi = asset.calculate_roi().expect("ROI should be calculated");
    assert_eq!(roi, dec!(-19.00));
}

#[test]
fn test_calculate_roi_with_zero_purchase_price() {
    // Edge case: purchase price is zero (e.g., gifted asset)
    // ROI should return None to avoid division by zero
    let asset = create_test_asset(
        dec!(100000.00),
        Decimal::ZERO,
        dec!(5000.00),
        dec!(1000.00),
    );

    let roi = asset.calculate_roi();
    assert!(roi.is_none(), "ROI should be None when purchase price is zero");
}

#[test]
fn test_calculate_roi_break_even() {
    // Asset purchased for $100,000, still worth $100,000
    // Revenue: $3,000, Fees: $3,000
    // Expected ROI: ((100,000 + 3,000 - 3,000) - 100,000) / 100,000 × 100 = 0%
    let asset = create_test_asset(
        dec!(100000.00),
        dec!(100000.00),
        dec!(3000.00),
        dec!(3000.00),
    );

    let roi = asset.calculate_roi().expect("ROI should be calculated");
    assert_eq!(roi, Decimal::ZERO);
}

#[test]
fn test_calculate_yield_positive() {
    // Asset purchased for $100,000
    // Revenue: $8,000, Fees: $2,000
    // Expected Yield: (8,000 - 2,000) / 100,000 × 100 = 6%
    let asset = create_test_asset(
        dec!(100000.00),
        dec!(100000.00),
        dec!(8000.00),
        dec!(2000.00),
    );

    let yield_pct = asset.calculate_yield().expect("Yield should be calculated");
    assert_eq!(yield_pct, dec!(6.00));
}

#[test]
fn test_calculate_yield_negative() {
    // Asset purchased for $100,000
    // Revenue: $2,000, Fees: $5,000 (fees exceed revenue)
    // Expected Yield: (2,000 - 5,000) / 100,000 × 100 = -3%
    let asset = create_test_asset(
        dec!(100000.00),
        dec!(100000.00),
        dec!(2000.00),
        dec!(5000.00),
    );

    let yield_pct = asset.calculate_yield().expect("Yield should be calculated");
    assert_eq!(yield_pct, dec!(-3.00));
}

#[test]
fn test_calculate_yield_with_zero_purchase_price() {
    // Edge case: purchase price is zero
    // Yield should return None to avoid division by zero
    let asset = create_test_asset(
        dec!(100000.00),
        Decimal::ZERO,
        dec!(5000.00),
        dec!(1000.00),
    );

    let yield_pct = asset.calculate_yield();
    assert!(yield_pct.is_none(), "Yield should be None when purchase price is zero");
}

#[test]
fn test_calculate_appreciation_positive() {
    // Asset purchased for $100,000, now worth $125,000
    // Expected Appreciation: (125,000 - 100,000) / 100,000 × 100 = 25%
    let asset = create_test_asset(
        dec!(125000.00),
        dec!(100000.00),
        dec!(5000.00),
        dec!(1000.00),
    );

    let appreciation = asset.calculate_appreciation().expect("Appreciation should be calculated");
    assert_eq!(appreciation, dec!(25.00));
}

#[test]
fn test_calculate_appreciation_negative() {
    // Asset purchased for $100,000, now worth $75,000
    // Expected Appreciation: (75,000 - 100,000) / 100,000 × 100 = -25%
    let asset = create_test_asset(
        dec!(75000.00),
        dec!(100000.00),
        dec!(5000.00),
        dec!(1000.00),
    );

    let appreciation = asset.calculate_appreciation().expect("Appreciation should be calculated");
    assert_eq!(appreciation, dec!(-25.00));
}

#[test]
fn test_calculate_appreciation_with_zero_purchase_price() {
    // Edge case: purchase price is zero
    // Appreciation should return None to avoid division by zero
    let asset = create_test_asset(
        dec!(100000.00),
        Decimal::ZERO,
        dec!(5000.00),
        dec!(1000.00),
    );

    let appreciation = asset.calculate_appreciation();
    assert!(appreciation.is_none(), "Appreciation should be None when purchase price is zero");
}

#[test]
fn test_calculate_total_return_positive() {
    // Asset purchased for $100,000, now worth $120,000
    // Revenue: $5,000, Fees: $1,000
    // Expected Total Return: (120,000 + 5,000 - 1,000) - 100,000 = $24,000
    let asset = create_test_asset(
        dec!(120000.00),
        dec!(100000.00),
        dec!(5000.00),
        dec!(1000.00),
    );

    let total_return = asset.calculate_total_return();
    assert_eq!(total_return, dec!(24000.00));
}

#[test]
fn test_calculate_total_return_negative() {
    // Asset purchased for $100,000, now worth $80,000
    // Revenue: $2,000, Fees: $1,000
    // Expected Total Return: (80,000 + 2,000 - 1,000) - 100,000 = -$19,000
    let asset = create_test_asset(
        dec!(80000.00),
        dec!(100000.00),
        dec!(2000.00),
        dec!(1000.00),
    );

    let total_return = asset.calculate_total_return();
    assert_eq!(total_return, dec!(-19000.00));
}

#[test]
fn test_with_performance_metrics_populates_all_fields() {
    // Create asset with valid purchase price
    let asset = create_test_asset(
        dec!(120000.00),
        dec!(100000.00),
        dec!(5000.00),
        dec!(1000.00),
    );

    // Apply performance metrics
    let asset_with_metrics = asset.with_performance_metrics();

    // Verify all metrics are populated
    assert!(asset_with_metrics.roi_percentage.is_some(), "ROI should be populated");
    assert!(asset_with_metrics.yield_percentage.is_some(), "Yield should be populated");
    assert!(asset_with_metrics.appreciation_percentage.is_some(), "Appreciation should be populated");
    assert!(asset_with_metrics.total_return_usd.is_some(), "Total return should be populated");

    // Verify values are correct
    assert_eq!(asset_with_metrics.roi_percentage.unwrap(), dec!(24.00));
    assert_eq!(asset_with_metrics.yield_percentage.unwrap(), dec!(4.00));
    assert_eq!(asset_with_metrics.appreciation_percentage.unwrap(), dec!(20.00));
    assert_eq!(asset_with_metrics.total_return_usd.unwrap(), dec!(24000.00));
}

#[test]
fn test_with_performance_metrics_handles_zero_purchase_price() {
    // Create asset with zero purchase price
    let asset = create_test_asset(
        dec!(100000.00),
        Decimal::ZERO,
        dec!(5000.00),
        dec!(1000.00),
    );

    // Apply performance metrics
    let asset_with_metrics = asset.with_performance_metrics();

    // Verify percentage metrics are None (division by zero)
    assert!(asset_with_metrics.roi_percentage.is_none(), "ROI should be None");
    assert!(asset_with_metrics.yield_percentage.is_none(), "Yield should be None");
    assert!(asset_with_metrics.appreciation_percentage.is_none(), "Appreciation should be None");

    // Total return should still be calculated (no division)
    assert!(asset_with_metrics.total_return_usd.is_some(), "Total return should be populated");
    assert_eq!(asset_with_metrics.total_return_usd.unwrap(), dec!(104000.00));
}

#[test]
fn test_property_70_roi_calculation() {
    // Property 70: ROI Calculation
    // For any asset in a user's portfolio, the ROI SHALL be calculated as
    // ((current value + revenue received - fees paid) - purchase price) / purchase price × 100%

    // Test Case 1: Profitable investment
    let asset1 = create_test_asset(
        dec!(150000.00),  // current value
        dec!(100000.00),  // purchase price
        dec!(10000.00),   // revenue
        dec!(2000.00),    // fees
    );
    let roi1 = asset1.calculate_roi().unwrap();
    // Expected: ((150,000 + 10,000 - 2,000) - 100,000) / 100,000 × 100 = 58%
    assert_eq!(roi1, dec!(58.00), "ROI calculation for profitable investment");

    // Test Case 2: Loss-making investment
    let asset2 = create_test_asset(
        dec!(70000.00),   // current value
        dec!(100000.00),  // purchase price
        dec!(5000.00),    // revenue
        dec!(3000.00),    // fees
    );
    let roi2 = asset2.calculate_roi().unwrap();
    // Expected: ((70,000 + 5,000 - 3,000) - 100,000) / 100,000 × 100 = -28%
    assert_eq!(roi2, dec!(-28.00), "ROI calculation for loss-making investment");

    // Test Case 3: Break-even investment
    let asset3 = create_test_asset(
        dec!(95000.00),   // current value
        dec!(100000.00),  // purchase price
        dec!(8000.00),    // revenue
        dec!(3000.00),    // fees
    );
    let roi3 = asset3.calculate_roi().unwrap();
    // Expected: ((95,000 + 8,000 - 3,000) - 100,000) / 100,000 × 100 = 0%
    assert_eq!(roi3, Decimal::ZERO, "ROI calculation for break-even investment");
}

#[test]
fn test_roi_yield_appreciation_relationship() {
    // ROI = Yield + Appreciation
    // This relationship should hold for all assets
    let asset = create_test_asset(
        dec!(125000.00),  // current value
        dec!(100000.00),  // purchase price
        dec!(8000.00),    // revenue
        dec!(2000.00),    // fees
    );

    let roi = asset.calculate_roi().unwrap();
    let yield_pct = asset.calculate_yield().unwrap();
    let appreciation = asset.calculate_appreciation().unwrap();

    // ROI = ((125,000 + 8,000 - 2,000) - 100,000) / 100,000 × 100 = 31%
    // Yield = (8,000 - 2,000) / 100,000 × 100 = 6%
    // Appreciation = (125,000 - 100,000) / 100,000 × 100 = 25%
    // ROI should equal Yield + Appreciation
    assert_eq!(roi, yield_pct + appreciation, "ROI should equal Yield + Appreciation");
}

#[test]
fn test_performance_metrics_with_fractional_values() {
    // Test with precise decimal values
    let asset = create_test_asset(
        dec!(123456.78),  // current value
        dec!(100000.00),  // purchase price
        dec!(7890.12),    // revenue
        dec!(1234.56),    // fees
    );

    let asset_with_metrics = asset.with_performance_metrics();

    // ROI = ((123,456.78 + 7,890.12 - 1,234.56) - 100,000) / 100,000 × 100
    //     = 30,112.34 / 100,000 × 100 = 30.11234%
    let expected_roi = dec!(30.11234);
    assert_eq!(
        asset_with_metrics.roi_percentage.unwrap(),
        expected_roi,
        "ROI calculation with fractional values"
    );

    // Yield = (7,890.12 - 1,234.56) / 100,000 × 100 = 6.65556%
    let expected_yield = dec!(6.65556);
    assert_eq!(
        asset_with_metrics.yield_percentage.unwrap(),
        expected_yield,
        "Yield calculation with fractional values"
    );

    // Appreciation = (123,456.78 - 100,000) / 100,000 × 100 = 23.45678%
    let expected_appreciation = dec!(23.45678);
    assert_eq!(
        asset_with_metrics.appreciation_percentage.unwrap(),
        expected_appreciation,
        "Appreciation calculation with fractional values"
    );
}

#[test]
fn test_performance_metrics_with_small_values() {
    // Test with small investment amounts
    let asset = create_test_asset(
        dec!(1250.00),    // current value
        dec!(1000.00),    // purchase price
        dec!(50.00),      // revenue
        dec!(10.00),      // fees
    );

    let asset_with_metrics = asset.with_performance_metrics();

    // ROI = ((1,250 + 50 - 10) - 1,000) / 1,000 × 100 = 29%
    assert_eq!(asset_with_metrics.roi_percentage.unwrap(), dec!(29.00));

    // Yield = (50 - 10) / 1,000 × 100 = 4%
    assert_eq!(asset_with_metrics.yield_percentage.unwrap(), dec!(4.00));

    // Appreciation = (1,250 - 1,000) / 1,000 × 100 = 25%
    assert_eq!(asset_with_metrics.appreciation_percentage.unwrap(), dec!(25.00));
}

#[test]
fn test_performance_metrics_with_large_values() {
    // Test with large investment amounts (millions)
    let asset = create_test_asset(
        dec!(5500000.00),  // current value
        dec!(5000000.00),  // purchase price
        dec!(250000.00),   // revenue
        dec!(50000.00),    // fees
    );

    let asset_with_metrics = asset.with_performance_metrics();

    // ROI = ((5,500,000 + 250,000 - 50,000) - 5,000,000) / 5,000,000 × 100 = 14%
    assert_eq!(asset_with_metrics.roi_percentage.unwrap(), dec!(14.00));

    // Yield = (250,000 - 50,000) / 5,000,000 × 100 = 4%
    assert_eq!(asset_with_metrics.yield_percentage.unwrap(), dec!(4.00));

    // Appreciation = (5,500,000 - 5,000,000) / 5,000,000 × 100 = 10%
    assert_eq!(asset_with_metrics.appreciation_percentage.unwrap(), dec!(10.00));
}

#[test]
fn test_performance_metrics_serialization() {
    // Test that performance metrics can be serialized to JSON
    let asset = create_test_asset(
        dec!(120000.00),
        dec!(100000.00),
        dec!(5000.00),
        dec!(1000.00),
    ).with_performance_metrics();

    let json = serde_json::to_string(&asset).expect("Should serialize to JSON");
    
    // Verify JSON contains performance metrics
    assert!(json.contains("roi_percentage"), "JSON should contain ROI");
    assert!(json.contains("yield_percentage"), "JSON should contain yield");
    assert!(json.contains("appreciation_percentage"), "JSON should contain appreciation");
    assert!(json.contains("total_return_usd"), "JSON should contain total return");
}

#[test]
fn test_performance_metrics_with_no_revenue_or_fees() {
    // Test asset with only capital appreciation (no income or fees)
    let asset = create_test_asset(
        dec!(150000.00),  // current value
        dec!(100000.00),  // purchase price
        Decimal::ZERO,    // no revenue
        Decimal::ZERO,    // no fees
    );

    let asset_with_metrics = asset.with_performance_metrics();

    // ROI = Appreciation (no income component)
    // ROI = ((150,000 + 0 - 0) - 100,000) / 100,000 × 100 = 50%
    assert_eq!(asset_with_metrics.roi_percentage.unwrap(), dec!(50.00));

    // Yield = 0% (no income)
    assert_eq!(asset_with_metrics.yield_percentage.unwrap(), Decimal::ZERO);

    // Appreciation = 50%
    assert_eq!(asset_with_metrics.appreciation_percentage.unwrap(), dec!(50.00));

    // Total return = $50,000
    assert_eq!(asset_with_metrics.total_return_usd.unwrap(), dec!(50000.00));
}
