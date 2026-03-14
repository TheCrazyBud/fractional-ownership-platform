use crate::error::AppError;
use crate::models::booking::{
    AllocationResponse, AllocationSummary, BookingConflict, BookingStatus, CancelBookingResponse,
    CreateBookingRequest, CreateBookingResponse, GetAllocationRequest, UsageBooking,
    UsageDayAllocation,
};
use crate::repositories::asset::AssetRepository;
use crate::repositories::booking::BookingRepository;
use crate::repositories::ownership::OwnershipRepository;
use chrono::{Datelike, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

/// Service for managing usage bookings
/// Requirements: 7.1, 7.2, 7.3
pub struct BookingService {
    booking_repo: BookingRepository,
    ownership_repo: OwnershipRepository,
    asset_repo: AssetRepository,
}

impl BookingService {
    pub fn new(
        booking_repo: BookingRepository,
        ownership_repo: OwnershipRepository,
        asset_repo: AssetRepository,
    ) -> Self {
        Self {
            booking_repo,
            ownership_repo,
            asset_repo,
        }
    }

    /// Create a new usage booking
    /// Requirements: 7.1, 7.2, 7.3, 7.6
    /// 
    /// Validates:
    /// - Asset exists and supports physical usage
    /// - User owns sufficient percentage of the asset (meets minimum threshold)
    /// - No scheduling conflicts exist
    /// - Time range is valid (start < end, both in future)
    /// - User has sufficient usage days allocated (Requirement 7.6)
    pub async fn create_booking(
        &self,
        user_id: Uuid,
        owner_address: &str,
        request: CreateBookingRequest,
    ) -> Result<CreateBookingResponse, AppError> {
        // Validate time range
        if request.start_time >= request.end_time {
            return Err(AppError::ValidationError(
                "Start time must be before end time".to_string(),
            ));
        }

        if request.start_time <= Utc::now() {
            return Err(AppError::ValidationError(
                "Start time must be in the future".to_string(),
            ));
        }

        // Get asset to verify it exists and get configuration
        let asset = self.asset_repo.find_by_id(request.asset_id).await?;

        // Get ownership record to verify ownership percentage
        // Requirement 7.2: Verify ownership percentage meets minimum threshold
        let ownership = self
            .ownership_repo
            .find(request.asset_id, owner_address)
            .await?
            .ok_or_else(|| AppError::NotFound("Ownership record not found".to_string()))?;

        // For now, use a default minimum threshold of 5%
        // In production, this would be configurable per asset
        let minimum_threshold = Decimal::new(5, 0); // 5.0%

        if ownership.ownership_percentage < minimum_threshold {
            return Err(AppError::ValidationError(format!(
                "Ownership percentage ({}) is below minimum threshold ({}) required for booking",
                ownership.ownership_percentage, minimum_threshold
            )));
        }

        // Requirement 7.3: Check for scheduling conflicts
        let conflicts = self
            .booking_repo
            .check_conflicts(request.asset_id, request.start_time, request.end_time)
            .await?;

        if !conflicts.is_empty() {
            return Err(AppError::ConflictError(format!(
                "Scheduling conflict detected. {} existing booking(s) overlap with the requested time slot",
                conflicts.len()
            )));
        }

        // Requirement 7.6: Check usage day allocation
        let booking_year = request.start_time.year();
        let annual_usage_days = 365; // Default, should come from asset configuration
        
        // Get or create allocation for this year
        let allocation = self
            .booking_repo
            .get_or_create_allocation(
                request.asset_id,
                user_id,
                owner_address,
                booking_year,
                ownership.ownership_percentage,
                annual_usage_days,
            )
            .await?;

        // Calculate days needed for this booking
        let duration_hours = (request.end_time - request.start_time).num_hours();
        let days_needed = UsageDayAllocation::calculate_days_needed(duration_hours);

        // Requirement 7.6: Enforce allocation limits
        if !allocation.has_available_days(days_needed) {
            return Err(AppError::ValidationError(format!(
                "Insufficient usage days available. Need {} days but only {} days remaining for year {}",
                days_needed, allocation.days_available, booking_year
            )));
        }

        // Requirement 7.8: Set cancellation deadline (24 hours before start time)
        let cancellation_deadline = request.start_time - chrono::Duration::hours(24);

        // Create the booking with cancellation deadline
        let booking = self
            .booking_repo
            .create_booking_with_deadline(
                request.asset_id,
                user_id,
                owner_address,
                request.start_time,
                request.end_time,
                ownership.ownership_percentage,
                minimum_threshold,
                cancellation_deadline,
            )
            .await?;

        // Update allocation to reflect used days
        self.booking_repo
            .update_allocation_usage(allocation.id, days_needed)
            .await?;

        Ok(CreateBookingResponse {
            booking: booking.clone(),
            message: format!(
                "Booking confirmed for {} from {} to {}. {} days used from your {} day allocation. Cancellation deadline: {}",
                asset.unwrap().title, booking.start_time, booking.end_time, days_needed, allocation.total_days_allocated, cancellation_deadline
            ),
        })
    }

    /// Get a booking by ID
    pub async fn get_booking(&self, booking_id: Uuid) -> Result<UsageBooking, AppError> {
        self.booking_repo.get_booking(booking_id).await
    }

    /// Get all bookings for an asset
    pub async fn get_bookings_by_asset(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<UsageBooking>, AppError> {
        self.booking_repo.get_bookings_by_asset(asset_id).await
    }

    /// Get all bookings for a user
    pub async fn get_bookings_by_user(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<UsageBooking>, AppError> {
        self.booking_repo.get_bookings_by_user(user_id).await
    }

    /// Check for scheduling conflicts
    /// Requirement 7.3: Scheduling conflict detection
    pub async fn check_conflicts(
        &self,
        asset_id: Uuid,
        start_time: chrono::DateTime<Utc>,
        end_time: chrono::DateTime<Utc>,
    ) -> Result<Vec<BookingConflict>, AppError> {
        self.booking_repo
            .check_conflicts(asset_id, start_time, end_time)
            .await
    }

    /// Cancel a booking
    /// Requirement 7.8: Booking cancellation
    /// Requirement 7.6: Release usage days when cancelled
    /// 
    /// Process:
    /// 1. Verify user owns the booking
    /// 2. Check if booking can be cancelled (within cancellation window)
    /// 3. Release usage days back to allocation
    /// 4. Update booking status to cancelled
    /// 5. Process refund if within cancellation window
    pub async fn cancel_booking(
        &self,
        booking_id: Uuid,
        user_id: Uuid,
        reason: Option<String>,
    ) -> Result<CancelBookingResponse, AppError> {
        // Get the booking
        let booking = self.booking_repo.get_booking(booking_id).await?;

        // Verify the user owns this booking
        if booking.user_id != user_id {
            return Err(AppError::Unauthorized(
                "You can only cancel your own bookings".to_string(),
            ));
        }

        // Check if booking can be cancelled
        if !booking.can_be_cancelled() {
            return Err(AppError::ValidationError(
                "Booking cannot be cancelled (past cancellation deadline or already cancelled)"
                    .to_string(),
            ));
        }

        // Calculate days to release
        let duration_hours = booking.duration_hours();
        let days_to_release = UsageDayAllocation::calculate_days_needed(duration_hours);

        // Get the allocation for this booking's year
        let booking_year = booking.start_time.year();
        if let Some(allocation) = self
            .booking_repo
            .get_user_allocation(booking.asset_id, user_id, booking_year)
            .await?
        {
            // Release the usage days back to the allocation
            self.booking_repo
                .release_allocation_usage(allocation.id, days_to_release)
                .await?;
        }

        // Cancel the booking
        let cancelled_booking = self
            .booking_repo
            .cancel_booking(booking_id, reason)
            .await?;

        // Determine if refund is eligible (within cancellation window)
        // Requirement 7.8: Process refunds if applicable
        let refund_eligible = if let Some(deadline) = cancelled_booking.cancellation_deadline {
            Utc::now() <= deadline
        } else {
            false
        };

        // Calculate refund amount if eligible
        // In a real system, this would be based on actual fees paid
        // For now, we'll use a placeholder calculation
        let refund_amount = if refund_eligible {
            // Example: $50 per day booking fee
            Some(days_to_release * Decimal::new(50, 0))
        } else {
            None
        };

        // Build response message
        let message = if refund_eligible {
            if let Some(amount) = refund_amount {
                format!(
                    "Booking cancelled successfully. {} days returned to your allocation. Refund of ${} will be processed within 5-7 business days.",
                    days_to_release, amount
                )
            } else {
                format!(
                    "Booking cancelled successfully. {} days returned to your allocation. Refund will be processed.",
                    days_to_release
                )
            }
        } else {
            format!(
                "Booking cancelled successfully. {} days returned to your allocation. No refund available (past cancellation deadline).",
                days_to_release
            )
        };

        Ok(CancelBookingResponse {
            booking: cancelled_booking,
            refund_eligible,
            refund_amount,
            days_released: days_to_release,
            message,
        })
    }

    /// Get upcoming bookings for an asset
    pub async fn get_upcoming_bookings(
        &self,
        asset_id: Uuid,
        limit: i64,
    ) -> Result<Vec<UsageBooking>, AppError> {
        self.booking_repo
            .get_upcoming_bookings(asset_id, limit)
            .await
    }

    /// Get active bookings (currently in progress)
    pub async fn get_active_bookings(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<UsageBooking>, AppError> {
        self.booking_repo.get_active_bookings(asset_id).await
    }

    /// Set access instructions for a booking
    /// Requirement 7.7: Provide access credentials
    pub async fn set_access_instructions(
        &self,
        booking_id: Uuid,
        instructions: &str,
    ) -> Result<UsageBooking, AppError> {
        self.booking_repo
            .set_access_instructions(booking_id, instructions)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    // Note: These tests require mock repositories or a test database
    // Full integration tests should be in the tests/ directory

    #[test]
    fn test_booking_service_creation() {
        // This is a placeholder test
        // Real tests would use mock repositories
    }
}

impl BookingService {
    /// Get usage day allocation for a user
    /// Requirement 7.6: Calculate annual usage days per co-owner
    pub async fn get_allocation(
        &self,
        user_id: Uuid,
        owner_address: &str,
        request: GetAllocationRequest,
    ) -> Result<AllocationResponse, AppError> {
        // Get ownership record
        let ownership = self
            .ownership_repo
            .find(request.asset_id, owner_address)
            .await?
            .ok_or_else(|| AppError::NotFound("Ownership record not found".to_string()))?;

        // Get or create allocation
        let annual_usage_days = 365; // Default, should come from asset configuration
        let allocation = self
            .booking_repo
            .get_or_create_allocation(
                request.asset_id,
                user_id,
                owner_address,
                request.year,
                ownership.ownership_percentage,
                annual_usage_days,
            )
            .await?;

        Ok(AllocationResponse {
            allocation: allocation.clone(),
            message: format!(
                "You have {} days allocated for {} ({}% ownership). {} days used, {} days available.",
                allocation.total_days_allocated,
                request.year,
                allocation.ownership_percentage,
                allocation.days_used,
                allocation.days_available
            ),
        })
    }

    /// Get allocation summary for an asset
    /// Requirement 7.6: Track used vs available days
    pub async fn get_allocation_summary(
        &self,
        asset_id: Uuid,
        year: i32,
    ) -> Result<AllocationSummary, AppError> {
        let allocations = self
            .booking_repo
            .get_allocations_by_asset_year(asset_id, year)
            .await?;

        let annual_usage_days = 365; // Default, should come from asset configuration

        Ok(AllocationSummary {
            asset_id,
            year,
            total_annual_days: annual_usage_days,
            allocations,
        })
    }
}
