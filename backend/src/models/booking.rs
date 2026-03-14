use chrono::{DateTime, Datelike, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Usage booking status
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BookingStatus {
    Pending,
    Confirmed,
    Cancelled,
    Completed,
}

impl std::fmt::Display for BookingStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BookingStatus::Pending => write!(f, "PENDING"),
            BookingStatus::Confirmed => write!(f, "CONFIRMED"),
            BookingStatus::Cancelled => write!(f, "CANCELLED"),
            BookingStatus::Completed => write!(f, "COMPLETED"),
        }
    }
}

/// Usage booking for physical asset usage scheduling
/// Requirements: 7.1, 7.2, 7.3
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UsageBooking {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub user_id: Uuid,
    pub owner_address: String,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub status: BookingStatus,
    pub ownership_percentage: Decimal,
    pub minimum_threshold: Decimal,
    pub access_instructions: Option<String>,
    pub cancellation_deadline: Option<DateTime<Utc>>,
    pub cancelled_at: Option<DateTime<Utc>>,
    pub cancellation_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Request to create a usage booking
/// Requirements: 7.1, 7.2, 7.3
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBookingRequest {
    pub asset_id: Uuid,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
}

/// Response after creating a booking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBookingResponse {
    pub booking: UsageBooking,
    pub message: String,
}

/// Request to cancel a booking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelBookingRequest {
    pub reason: Option<String>,
}

/// Response after cancelling a booking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelBookingResponse {
    pub booking: UsageBooking,
    pub refund_eligible: bool,
    pub refund_amount: Option<Decimal>,
    pub days_released: Decimal,
    pub message: String,
}

/// Booking conflict information
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BookingConflict {
    pub booking_id: Uuid,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub owner_address: String,
}

impl UsageBooking {
    /// Check if booking is active (confirmed and not past)
    pub fn is_active(&self) -> bool {
        self.status == BookingStatus::Confirmed && self.end_time > Utc::now()
    }

    /// Check if booking is in the past
    pub fn is_past(&self) -> bool {
        self.end_time < Utc::now()
    }

    /// Check if booking can be cancelled
    pub fn can_be_cancelled(&self) -> bool {
        if self.status != BookingStatus::Confirmed {
            return false;
        }

        // Check if we're past the cancellation deadline
        if let Some(deadline) = self.cancellation_deadline {
            Utc::now() <= deadline
        } else {
            // If no deadline set, allow cancellation before start time
            Utc::now() < self.start_time
        }
    }

    /// Check if booking overlaps with a given time range
    pub fn overlaps_with(&self, start: DateTime<Utc>, end: DateTime<Utc>) -> bool {
        // Two time ranges overlap if:
        // start1 < end2 AND start2 < end1
        self.start_time < end && start < self.end_time
    }

    /// Calculate duration in hours
    pub fn duration_hours(&self) -> i64 {
        (self.end_time - self.start_time).num_hours()
    }

    /// Calculate duration in days
    pub fn duration_days(&self) -> i64 {
        (self.end_time - self.start_time).num_days()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;
    use rust_decimal_macros::dec;

    fn create_test_booking(
        start_offset_hours: i64,
        end_offset_hours: i64,
        status: BookingStatus,
    ) -> UsageBooking {
        let now = Utc::now();
        UsageBooking {
            id: Uuid::new_v4(),
            asset_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            owner_address: "test_address".to_string(),
            start_time: now + Duration::hours(start_offset_hours),
            end_time: now + Duration::hours(end_offset_hours),
            status,
            ownership_percentage: dec!(10.0),
            minimum_threshold: dec!(5.0),
            access_instructions: None,
            cancellation_deadline: Some(now + Duration::hours(start_offset_hours - 24)),
            cancelled_at: None,
            cancellation_reason: None,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn test_is_active_when_confirmed_and_future() {
        let booking = create_test_booking(1, 5, BookingStatus::Confirmed);
        assert!(booking.is_active());
    }

    #[test]
    fn test_is_active_when_confirmed_but_past() {
        let booking = create_test_booking(-5, -1, BookingStatus::Confirmed);
        assert!(!booking.is_active());
    }

    #[test]
    fn test_is_active_when_cancelled() {
        let booking = create_test_booking(1, 5, BookingStatus::Cancelled);
        assert!(!booking.is_active());
    }

    #[test]
    fn test_is_past_when_past() {
        let booking = create_test_booking(-5, -1, BookingStatus::Confirmed);
        assert!(booking.is_past());
    }

    #[test]
    fn test_is_past_when_future() {
        let booking = create_test_booking(1, 5, BookingStatus::Confirmed);
        assert!(!booking.is_past());
    }

    #[test]
    fn test_can_be_cancelled_when_before_deadline() {
        let booking = create_test_booking(48, 72, BookingStatus::Confirmed);
        assert!(booking.can_be_cancelled());
    }

    #[test]
    fn test_can_be_cancelled_when_after_deadline() {
        let booking = create_test_booking(1, 5, BookingStatus::Confirmed);
        assert!(!booking.can_be_cancelled());
    }

    #[test]
    fn test_can_be_cancelled_when_already_cancelled() {
        let booking = create_test_booking(48, 72, BookingStatus::Cancelled);
        assert!(!booking.can_be_cancelled());
    }

    #[test]
    fn test_overlaps_with_when_overlapping() {
        let booking = create_test_booking(10, 20, BookingStatus::Confirmed);
        let start = Utc::now() + Duration::hours(15);
        let end = Utc::now() + Duration::hours(25);
        assert!(booking.overlaps_with(start, end));
    }

    #[test]
    fn test_overlaps_with_when_not_overlapping() {
        let booking = create_test_booking(10, 20, BookingStatus::Confirmed);
        let start = Utc::now() + Duration::hours(25);
        let end = Utc::now() + Duration::hours(30);
        assert!(!booking.overlaps_with(start, end));
    }

    #[test]
    fn test_overlaps_with_when_adjacent() {
        let booking = create_test_booking(10, 20, BookingStatus::Confirmed);
        let start = Utc::now() + Duration::hours(20);
        let end = Utc::now() + Duration::hours(30);
        // Adjacent bookings should not overlap (end1 == start2)
        assert!(!booking.overlaps_with(start, end));
    }

    #[test]
    fn test_overlaps_with_when_contained() {
        let booking = create_test_booking(10, 20, BookingStatus::Confirmed);
        let start = Utc::now() + Duration::hours(12);
        let end = Utc::now() + Duration::hours(18);
        assert!(booking.overlaps_with(start, end));
    }

    #[test]
    fn test_overlaps_with_when_containing() {
        let booking = create_test_booking(10, 20, BookingStatus::Confirmed);
        let start = Utc::now() + Duration::hours(5);
        let end = Utc::now() + Duration::hours(25);
        assert!(booking.overlaps_with(start, end));
    }

    #[test]
    fn test_duration_hours() {
        let booking = create_test_booking(10, 20, BookingStatus::Confirmed);
        assert_eq!(booking.duration_hours(), 10);
    }

    #[test]
    fn test_duration_days() {
        let booking = create_test_booking(0, 72, BookingStatus::Confirmed);
        assert_eq!(booking.duration_days(), 3);
    }

    #[test]
    fn test_booking_status_display() {
        assert_eq!(BookingStatus::Pending.to_string(), "PENDING");
        assert_eq!(BookingStatus::Confirmed.to_string(), "CONFIRMED");
        assert_eq!(BookingStatus::Cancelled.to_string(), "CANCELLED");
        assert_eq!(BookingStatus::Completed.to_string(), "COMPLETED");
    }
}

/// Usage day allocation for a co-owner
/// Requirement 7.6: Allocate annual usage days proportional to ownership percentage
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UsageDayAllocation {
    pub id: Uuid,
    pub asset_id: Uuid,
    pub user_id: Uuid,
    pub owner_address: String,
    pub allocation_year: i32,
    pub ownership_percentage: Decimal,
    pub total_days_allocated: Decimal,
    pub days_used: Decimal,
    pub days_available: Decimal,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Request to get or create usage day allocation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetAllocationRequest {
    pub asset_id: Uuid,
    pub year: i32,
}

/// Response with usage day allocation details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllocationResponse {
    pub allocation: UsageDayAllocation,
    pub message: String,
}

/// Summary of usage day allocations for an asset
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllocationSummary {
    pub asset_id: Uuid,
    pub year: i32,
    pub total_annual_days: i32,
    pub allocations: Vec<UsageDayAllocation>,
}

impl UsageDayAllocation {
    /// Check if there are enough days available for a booking
    pub fn has_available_days(&self, days_needed: Decimal) -> bool {
        self.days_available >= days_needed
    }

    /// Calculate days needed for a booking duration
    pub fn calculate_days_needed(duration_hours: i64) -> Decimal {
        // Round up to nearest day
        let days = (duration_hours as f64 / 24.0).ceil();
        Decimal::from_f64_retain(days).unwrap_or(Decimal::ZERO)
    }

    /// Check if allocation is for current year
    pub fn is_current_year(&self) -> bool {
        let current_year = Utc::now().year();
        self.allocation_year == current_year
    }

    /// Calculate utilization percentage
    pub fn utilization_percentage(&self) -> Decimal {
        if self.total_days_allocated == Decimal::ZERO {
            return Decimal::ZERO;
        }
        (self.days_used / self.total_days_allocated) * Decimal::from(100)
    }
}

#[cfg(test)]
mod allocation_tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn create_test_allocation(
        total_days: Decimal,
        days_used: Decimal,
    ) -> UsageDayAllocation {
        let now = Utc::now();
        UsageDayAllocation {
            id: Uuid::new_v4(),
            asset_id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            owner_address: "test_address".to_string(),
            allocation_year: now.year(),
            ownership_percentage: dec!(10.0),
            total_days_allocated: total_days,
            days_used,
            days_available: total_days - days_used,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn test_has_available_days_when_sufficient() {
        let allocation = create_test_allocation(dec!(36.5), dec!(10.0));
        assert!(allocation.has_available_days(dec!(20.0)));
    }

    #[test]
    fn test_has_available_days_when_insufficient() {
        let allocation = create_test_allocation(dec!(36.5), dec!(30.0));
        assert!(!allocation.has_available_days(dec!(10.0)));
    }

    #[test]
    fn test_has_available_days_when_exact() {
        let allocation = create_test_allocation(dec!(36.5), dec!(30.0));
        assert!(allocation.has_available_days(dec!(6.5)));
    }

    #[test]
    fn test_calculate_days_needed_full_days() {
        let days = UsageDayAllocation::calculate_days_needed(48); // 2 days
        assert_eq!(days, dec!(2.0));
    }

    #[test]
    fn test_calculate_days_needed_partial_days() {
        let days = UsageDayAllocation::calculate_days_needed(30); // 1.25 days -> rounds to 2
        assert_eq!(days, dec!(2.0));
    }

    #[test]
    fn test_calculate_days_needed_single_hour() {
        let days = UsageDayAllocation::calculate_days_needed(1); // 0.04 days -> rounds to 1
        assert_eq!(days, dec!(1.0));
    }

    #[test]
    fn test_is_current_year() {
        let allocation = create_test_allocation(dec!(36.5), dec!(10.0));
        assert!(allocation.is_current_year());
    }

    #[test]
    fn test_utilization_percentage() {
        let allocation = create_test_allocation(dec!(36.5), dec!(18.25));
        let utilization = allocation.utilization_percentage();
        assert_eq!(utilization, dec!(50.0));
    }

    #[test]
    fn test_utilization_percentage_zero_allocation() {
        let allocation = create_test_allocation(dec!(0.0), dec!(0.0));
        let utilization = allocation.utilization_percentage();
        assert_eq!(utilization, dec!(0.0));
    }

    #[test]
    fn test_utilization_percentage_full() {
        let allocation = create_test_allocation(dec!(36.5), dec!(36.5));
        let utilization = allocation.utilization_percentage();
        assert_eq!(utilization, dec!(100.0));
    }
}
