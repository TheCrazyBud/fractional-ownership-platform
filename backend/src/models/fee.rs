use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};

/// Fee schedule for listing fees based on asset valuation
/// 
/// Requirements 1.6, 1.7: Platform SHALL charge listing fee to asset owner
/// and publish listing after payment confirmation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListingFeeSchedule {
    /// Tiers define fee percentages based on valuation ranges
    tiers: Vec<FeeTier>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeeTier {
    /// Minimum valuation for this tier (inclusive)
    pub min_valuation: Decimal,
    /// Maximum valuation for this tier (exclusive, None means no upper limit)
    pub max_valuation: Option<Decimal>,
    /// Fee percentage (e.g., 0.5 for 0.5%)
    pub fee_percentage: Decimal,
}

impl ListingFeeSchedule {
    /// Create default fee schedule
    /// 
    /// Tier structure:
    /// - $0 - $100,000: 1.0%
    /// - $100,000 - $1,000,000: 0.75%
    /// - $1,000,000 - $10,000,000: 0.5%
    /// - $10,000,000+: 0.25%
    pub fn default() -> Self {
        Self {
            tiers: vec![
                FeeTier {
                    min_valuation: dec!(0),
                    max_valuation: Some(dec!(100000)),
                    fee_percentage: dec!(1.0),
                },
                FeeTier {
                    min_valuation: dec!(100000),
                    max_valuation: Some(dec!(1000000)),
                    fee_percentage: dec!(0.75),
                },
                FeeTier {
                    min_valuation: dec!(1000000),
                    max_valuation: Some(dec!(10000000)),
                    fee_percentage: dec!(0.5),
                },
                FeeTier {
                    min_valuation: dec!(10000000),
                    max_valuation: None,
                    fee_percentage: dec!(0.25),
                },
            ],
        }
    }

    /// Calculate listing fee for a given asset valuation
    /// 
    /// Requirements 1.6: Calculated listing fee SHALL be proportional to asset valuation
    /// according to the fee schedule
    pub fn calculate_fee(&self, valuation: Decimal) -> Result<Decimal, String> {
        if valuation <= Decimal::ZERO {
            return Err("Valuation must be positive".to_string());
        }

        // Find the appropriate tier
        let tier = self
            .tiers
            .iter()
            .find(|t| {
                valuation >= t.min_valuation
                    && t.max_valuation
                        .map(|max| valuation < max)
                        .unwrap_or(true)
            })
            .ok_or_else(|| format!("No fee tier found for valuation: {}", valuation))?;

        // Calculate fee: valuation * (fee_percentage / 100)
        let fee = valuation * tier.fee_percentage / dec!(100);
        
        Ok(fee)
    }

    /// Get the fee tier for a given valuation
    pub fn get_tier(&self, valuation: Decimal) -> Option<&FeeTier> {
        self.tiers.iter().find(|t| {
            valuation >= t.min_valuation
                && t.max_valuation
                    .map(|max| valuation < max)
                    .unwrap_or(true)
        })
    }
}

/// Listing fee payment information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListingFeePayment {
    pub asset_id: uuid::Uuid,
    pub valuation: Decimal,
    pub fee_amount: Decimal,
    pub fee_percentage: Decimal,
    pub payment_required: bool,
}

impl ListingFeePayment {
    /// Create a new listing fee payment
    pub fn new(
        asset_id: uuid::Uuid,
        valuation: Decimal,
        fee_schedule: &ListingFeeSchedule,
    ) -> Result<Self, String> {
        let fee_amount = fee_schedule.calculate_fee(valuation)?;
        let tier = fee_schedule
            .get_tier(valuation)
            .ok_or_else(|| format!("No fee tier found for valuation: {}", valuation))?;

        Ok(Self {
            asset_id,
            valuation,
            fee_amount,
            fee_percentage: tier.fee_percentage,
            payment_required: fee_amount > Decimal::ZERO,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_calculate_fee_tier_1() {
        let schedule = ListingFeeSchedule::default();
        
        // $50,000 valuation should be 1.0% = $500
        let fee = schedule.calculate_fee(dec!(50000)).unwrap();
        assert_eq!(fee, dec!(500.00));
    }

    #[test]
    fn test_calculate_fee_tier_1_boundary() {
        let schedule = ListingFeeSchedule::default();
        
        // $99,999 valuation should be 1.0% = $999.99
        let fee = schedule.calculate_fee(dec!(99999)).unwrap();
        assert_eq!(fee, dec!(999.99));
    }

    #[test]
    fn test_calculate_fee_tier_2() {
        let schedule = ListingFeeSchedule::default();
        
        // $500,000 valuation should be 0.75% = $3,750
        let fee = schedule.calculate_fee(dec!(500000)).unwrap();
        assert_eq!(fee, dec!(3750.00));
    }

    #[test]
    fn test_calculate_fee_tier_2_boundary() {
        let schedule = ListingFeeSchedule::default();
        
        // $100,000 valuation should be 0.75% = $750
        let fee = schedule.calculate_fee(dec!(100000)).unwrap();
        assert_eq!(fee, dec!(750.00));
    }

    #[test]
    fn test_calculate_fee_tier_3() {
        let schedule = ListingFeeSchedule::default();
        
        // $5,000,000 valuation should be 0.5% = $25,000
        let fee = schedule.calculate_fee(dec!(5000000)).unwrap();
        assert_eq!(fee, dec!(25000.00));
    }

    #[test]
    fn test_calculate_fee_tier_4() {
        let schedule = ListingFeeSchedule::default();
        
        // $20,000,000 valuation should be 0.25% = $50,000
        let fee = schedule.calculate_fee(dec!(20000000)).unwrap();
        assert_eq!(fee, dec!(50000.00));
    }

    #[test]
    fn test_calculate_fee_zero_valuation() {
        let schedule = ListingFeeSchedule::default();
        
        let result = schedule.calculate_fee(dec!(0));
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Valuation must be positive");
    }

    #[test]
    fn test_calculate_fee_negative_valuation() {
        let schedule = ListingFeeSchedule::default();
        
        let result = schedule.calculate_fee(dec!(-1000));
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Valuation must be positive");
    }

    #[test]
    fn test_get_tier() {
        let schedule = ListingFeeSchedule::default();
        
        let tier = schedule.get_tier(dec!(50000)).unwrap();
        assert_eq!(tier.fee_percentage, dec!(1.0));
        
        let tier = schedule.get_tier(dec!(500000)).unwrap();
        assert_eq!(tier.fee_percentage, dec!(0.75));
        
        let tier = schedule.get_tier(dec!(5000000)).unwrap();
        assert_eq!(tier.fee_percentage, dec!(0.5));
        
        let tier = schedule.get_tier(dec!(20000000)).unwrap();
        assert_eq!(tier.fee_percentage, dec!(0.25));
    }

    #[test]
    fn test_listing_fee_payment_creation() {
        let schedule = ListingFeeSchedule::default();
        let asset_id = uuid::Uuid::new_v4();
        
        let payment = ListingFeePayment::new(asset_id, dec!(100000), &schedule).unwrap();
        
        assert_eq!(payment.asset_id, asset_id);
        assert_eq!(payment.valuation, dec!(100000));
        assert_eq!(payment.fee_amount, dec!(750.00));
        assert_eq!(payment.fee_percentage, dec!(0.75));
        assert!(payment.payment_required);
    }

    #[test]
    fn test_listing_fee_payment_invalid_valuation() {
        let schedule = ListingFeeSchedule::default();
        let asset_id = uuid::Uuid::new_v4();
        
        let result = ListingFeePayment::new(asset_id, dec!(0), &schedule);
        assert!(result.is_err());
    }
}
