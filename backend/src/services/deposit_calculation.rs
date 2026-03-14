use crate::error::AppError;
use crate::models::asset::Asset;
use crate::models::booking::UsageBooking;
use crate::repositories::asset::AssetRepository;
use crate::repositories::booking::BookingRepository;
use crate::services::risk_scoring::RiskScoringService;
use chrono::{Datelike, Utc};
use rust_decimal::Decimal;
use rust_decimal::prelude::*;
use uuid::Uuid;

/// Service for calculating security deposit amounts
/// Requirements: 23.1 - Dynamic deposit calculation
#[derive(Clone)]
pub struct DepositCalculationService {
    asset_repo: AssetRepository,
    booking_repo: BookingRepository,
    risk_scoring_service: RiskScoringService,
}

impl DepositCalculationService {
    pub fn new(
        asset_repo: AssetRepository,
        booking_repo: BookingRepository,
        risk_scoring_service: RiskScoringService,
    ) -> Self {
        Self {
            asset_repo,
            booking_repo,
            risk_scoring_service,
        }
    }

    /// Calculate security deposit amount for a booking
    /// 
    /// Formula: base_deposit * risk_multiplier * duration_factor * seasonal_factor
    /// 
    /// Where:
    /// - base_deposit = asset_value * 0.05 (5% of asset value)
    /// - risk_multiplier = 1.0 + (user_risk_score / 100) * 0.5 (1.0 to 1.5x based on risk)
    /// - duration_factor = 1.0 + (duration_days / 365) * 0.2 (longer bookings = higher deposit)
    /// - seasonal_factor = 1.0 to 1.3 (peak season = higher deposit)
    /// 
    /// # Arguments
    /// * `user_id` - User making the booking
    /// * `asset_id` - Asset being booked
    /// * `booking_duration_days` - Duration of booking in days
    /// 
    /// # Returns
    /// * `Result<DepositCalculation, AppError>` - Calculated deposit with breakdown
    /// 
    /// # Requirements
    /// * Validates: Requirements 23.1 (Dynamic deposit calculation)
    pub async fn calculate_deposit(
        &self,
        user_id: Uuid,
        asset_id: Uuid,
        booking_duration_days: i64,
    ) -> Result<DepositCalculation, AppError> {
        // Get asset to determine value
        let asset = self.asset_repo.find_by_id(asset_id).await?
            .ok_or_else(|| AppError::NotFound("Asset not found".to_string()))?;

        // Get user risk score
        let risk_profile = self.risk_scoring_service.calculate_risk_score(user_id).await?;

        // Calculate base deposit (5% of asset value)
        let base_deposit = asset.valuation * Decimal::from_str("0.05").unwrap();

        // Calculate risk multiplier (1.0 to 1.5x based on risk score 0-100)
        // Higher risk = higher deposit
        let risk_multiplier = Decimal::ONE + 
            (Decimal::from(risk_profile.risk_score) / Decimal::from(100)) * 
            Decimal::from_str("0.5").unwrap();

        // Calculate duration factor (longer bookings = slightly higher deposit)
        // Max 20% increase for year-long bookings
        let duration_factor = Decimal::ONE + 
            (Decimal::from(booking_duration_days) / Decimal::from(365)) * 
            Decimal::from_str("0.2").unwrap();

        // Calculate seasonal factor
        let seasonal_factor = self.calculate_seasonal_factor();

        // Final deposit calculation
        let deposit_amount = base_deposit * risk_multiplier * duration_factor * seasonal_factor;

        // Round to 2 decimal places
        let deposit_amount = deposit_amount.round_dp(2);

        Ok(DepositCalculation {
            deposit_amount,
            base_deposit,
            risk_multiplier,
            risk_score: risk_profile.risk_score,
            duration_factor,
            duration_days: booking_duration_days,
            seasonal_factor,
            asset_value: asset.valuation,
        })
    }

    /// Calculate seasonal adjustment factor
    /// 
    /// Peak seasons (summer months in Northern Hemisphere) have higher deposits
    /// to account for increased demand and potential wear.
    /// 
    /// - December-February: 1.0x (winter, low season)
    /// - March-May: 1.1x (spring, moderate season)
    /// - June-August: 1.3x (summer, peak season)
    /// - September-November: 1.1x (fall, moderate season)
    fn calculate_seasonal_factor(&self) -> Decimal {
        let now = Utc::now();
        let month = now.month();

        match month {
            12 | 1 | 2 => Decimal::ONE,                              // Winter: 1.0x
            3 | 4 | 5 => Decimal::from_str("1.1").unwrap(),          // Spring: 1.1x
            6 | 7 | 8 => Decimal::from_str("1.3").unwrap(),          // Summer: 1.3x (peak)
            9 | 10 | 11 => Decimal::from_str("1.1").unwrap(),        // Fall: 1.1x
            _ => Decimal::ONE,                                        // Fallback
        }
    }

    /// Calculate deposit for an existing booking
    /// 
    /// This is a convenience method that extracts booking details and calculates
    /// the deposit amount.
    /// 
    /// # Arguments
    /// * `booking_id` - ID of the booking
    /// 
    /// # Returns
    /// * `Result<DepositCalculation, AppError>` - Calculated deposit with breakdown
    pub async fn calculate_deposit_for_booking(
        &self,
        booking_id: Uuid,
    ) -> Result<DepositCalculation, AppError> {
        let booking = self.booking_repo.get_booking(booking_id).await?;
        let duration_days = booking.duration_days();

        self.calculate_deposit(booking.user_id, booking.asset_id, duration_days).await
    }
}

/// Detailed breakdown of deposit calculation
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DepositCalculation {
    /// Final calculated deposit amount
    pub deposit_amount: Decimal,
    /// Base deposit (5% of asset value)
    pub base_deposit: Decimal,
    /// Risk multiplier applied (1.0 to 1.5)
    pub risk_multiplier: Decimal,
    /// User's risk score (0-100)
    pub risk_score: i32,
    /// Duration factor applied (1.0+)
    pub duration_factor: Decimal,
    /// Booking duration in days
    pub duration_days: i64,
    /// Seasonal adjustment factor (1.0 to 1.3)
    pub seasonal_factor: Decimal,
    /// Asset valuation used in calculation
    pub asset_value: Decimal,
}

// TODO: Re-enable tests with proper mocking infrastructure
// #[cfg(test)]
// mod tests {
//     use super::*;
//
//     #[test]
//     fn test_seasonal_factor_winter() {
//         // Requires mock setup for repositories and services
//     }
// }
