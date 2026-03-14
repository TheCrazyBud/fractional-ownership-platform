use crate::error::AppError;
use crate::models::booking::{BookingConflict, BookingStatus, UsageBooking};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

/// Repository for managing usage bookings
/// Requirements: 7.1, 7.2, 7.3
#[derive(Clone)]
pub struct BookingRepository {
    pool: PgPool,
}

impl BookingRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new usage booking
    /// Requirements: 7.1, 7.2, 7.3
    pub async fn create_booking(
        &self,
        asset_id: Uuid,
        user_id: Uuid,
        owner_address: &str,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
        ownership_percentage: Decimal,
        minimum_threshold: Decimal,
    ) -> Result<UsageBooking, AppError> {
        let booking = sqlx::query_as::<_, UsageBooking>(
            r#"
            INSERT INTO usage_bookings (
                asset_id, user_id, owner_address, start_time, end_time,
                status, ownership_percentage, minimum_threshold
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING *
            "#,
        )
        .bind(asset_id)
        .bind(user_id)
        .bind(owner_address)
        .bind(start_time)
        .bind(end_time)
        .bind(BookingStatus::Confirmed)
        .bind(ownership_percentage)
        .bind(minimum_threshold)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(booking)
    }

    /// Create a new usage booking with cancellation deadline
    /// Requirements: 7.1, 7.2, 7.3, 7.8
    pub async fn create_booking_with_deadline(
        &self,
        asset_id: Uuid,
        user_id: Uuid,
        owner_address: &str,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
        ownership_percentage: Decimal,
        minimum_threshold: Decimal,
        cancellation_deadline: DateTime<Utc>,
    ) -> Result<UsageBooking, AppError> {
        let booking = sqlx::query_as::<_, UsageBooking>(
            r#"
            INSERT INTO usage_bookings (
                asset_id, user_id, owner_address, start_time, end_time,
                status, ownership_percentage, minimum_threshold, cancellation_deadline
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING *
            "#,
        )
        .bind(asset_id)
        .bind(user_id)
        .bind(owner_address)
        .bind(start_time)
        .bind(end_time)
        .bind(BookingStatus::Confirmed)
        .bind(ownership_percentage)
        .bind(minimum_threshold)
        .bind(cancellation_deadline)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(booking)
    }

    /// Get a booking by ID
    pub async fn get_booking(&self, booking_id: Uuid) -> Result<UsageBooking, AppError> {
        let booking = sqlx::query_as::<_, UsageBooking>(
            r#"
            SELECT * FROM usage_bookings
            WHERE id = $1
            "#,
        )
        .bind(booking_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::NotFound("Booking not found".to_string()))?;

        Ok(booking)
    }

    /// Get all bookings for an asset
    pub async fn get_bookings_by_asset(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<UsageBooking>, AppError> {
        let bookings = sqlx::query_as::<_, UsageBooking>(
            r#"
            SELECT * FROM usage_bookings
            WHERE asset_id = $1
            ORDER BY start_time ASC
            "#,
        )
        .bind(asset_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(bookings)
    }

    /// Get all bookings for a user
    pub async fn get_bookings_by_user(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<UsageBooking>, AppError> {
        let bookings = sqlx::query_as::<_, UsageBooking>(
            r#"
            SELECT * FROM usage_bookings
            WHERE user_id = $1
            ORDER BY start_time DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(bookings)
    }

    /// Check for scheduling conflicts
    /// Requirements: 7.3 - Scheduling conflict detection
    pub async fn check_conflicts(
        &self,
        asset_id: Uuid,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
    ) -> Result<Vec<BookingConflict>, AppError> {
        let conflicts = sqlx::query_as::<_, BookingConflict>(
            r#"
            SELECT id as booking_id, start_time, end_time, owner_address
            FROM usage_bookings
            WHERE asset_id = $1
              AND status IN ('CONFIRMED', 'PENDING')
              AND start_time < $3
              AND end_time > $2
            ORDER BY start_time ASC
            "#,
        )
        .bind(asset_id)
        .bind(start_time)
        .bind(end_time)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(conflicts)
    }

    /// Cancel a booking
    /// Requirements: 7.8 - Booking cancellation
    pub async fn cancel_booking(
        &self,
        booking_id: Uuid,
        reason: Option<String>,
    ) -> Result<UsageBooking, AppError> {
        let booking = sqlx::query_as::<_, UsageBooking>(
            r#"
            UPDATE usage_bookings
            SET status = $1,
                cancelled_at = $2,
                cancellation_reason = $3,
                updated_at = $2
            WHERE id = $4
            RETURNING *
            "#,
        )
        .bind(BookingStatus::Cancelled)
        .bind(Utc::now())
        .bind(reason)
        .bind(booking_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::NotFound("Booking not found".to_string()))?;

        Ok(booking)
    }

    /// Update booking status
    pub async fn update_booking_status(
        &self,
        booking_id: Uuid,
        status: BookingStatus,
    ) -> Result<UsageBooking, AppError> {
        let booking = sqlx::query_as::<_, UsageBooking>(
            r#"
            UPDATE usage_bookings
            SET status = $1,
                updated_at = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(status)
        .bind(Utc::now())
        .bind(booking_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::NotFound("Booking not found".to_string()))?;

        Ok(booking)
    }

    /// Set access instructions for a booking
    pub async fn set_access_instructions(
        &self,
        booking_id: Uuid,
        instructions: &str,
    ) -> Result<UsageBooking, AppError> {
        let booking = sqlx::query_as::<_, UsageBooking>(
            r#"
            UPDATE usage_bookings
            SET access_instructions = $1,
                updated_at = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(instructions)
        .bind(Utc::now())
        .bind(booking_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::NotFound("Booking not found".to_string()))?;

        Ok(booking)
    }

    /// Get upcoming bookings for an asset
    pub async fn get_upcoming_bookings(
        &self,
        asset_id: Uuid,
        limit: i64,
    ) -> Result<Vec<UsageBooking>, AppError> {
        let bookings = sqlx::query_as::<_, UsageBooking>(
            r#"
            SELECT * FROM usage_bookings
            WHERE asset_id = $1
              AND status = 'CONFIRMED'
              AND start_time > $2
            ORDER BY start_time ASC
            LIMIT $3
            "#,
        )
        .bind(asset_id)
        .bind(Utc::now())
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(bookings)
    }

    /// Get active bookings (confirmed and currently in progress)
    pub async fn get_active_bookings(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<UsageBooking>, AppError> {
        let now = Utc::now();
        let bookings = sqlx::query_as::<_, UsageBooking>(
            r#"
            SELECT * FROM usage_bookings
            WHERE asset_id = $1
              AND status = 'CONFIRMED'
              AND start_time <= $2
              AND end_time > $2
            ORDER BY start_time ASC
            "#,
        )
        .bind(asset_id)
        .bind(now)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(bookings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;
    use rust_decimal_macros::dec;

    // Note: These tests require a test database connection
    // They are integration tests and should be run with `cargo test --test '*'`

    #[tokio::test]
    #[ignore] // Requires database connection
    async fn test_create_booking() {
        // This would require a test database setup
        // See integration tests for full implementation
    }

    #[tokio::test]
    #[ignore]
    async fn test_check_conflicts() {
        // This would require a test database setup
        // See integration tests for full implementation
    }
}

impl BookingRepository {
    /// Get or create usage day allocation for a co-owner
    /// Requirement 7.6: Allocate annual usage days proportional to ownership percentage
    pub async fn get_or_create_allocation(
        &self,
        asset_id: Uuid,
        user_id: Uuid,
        owner_address: &str,
        year: i32,
        ownership_percentage: Decimal,
        annual_usage_days: i32,
    ) -> Result<crate::models::booking::UsageDayAllocation, AppError> {
        // Try to get existing allocation
        let existing = sqlx::query_as::<_, crate::models::booking::UsageDayAllocation>(
            r#"
            SELECT * FROM usage_day_allocations
            WHERE asset_id = $1 AND user_id = $2 AND allocation_year = $3
            "#,
        )
        .bind(asset_id)
        .bind(user_id)
        .bind(year)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        if let Some(allocation) = existing {
            return Ok(allocation);
        }

        // Calculate total days allocated: ownership% × annual_usage_days
        let total_days_allocated = (ownership_percentage / Decimal::from(100)) 
            * Decimal::from(annual_usage_days);

        // Create new allocation
        let allocation = sqlx::query_as::<_, crate::models::booking::UsageDayAllocation>(
            r#"
            INSERT INTO usage_day_allocations (
                asset_id, user_id, owner_address, allocation_year,
                ownership_percentage, total_days_allocated, days_used, days_available
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING *
            "#,
        )
        .bind(asset_id)
        .bind(user_id)
        .bind(owner_address)
        .bind(year)
        .bind(ownership_percentage)
        .bind(total_days_allocated)
        .bind(Decimal::ZERO) // days_used starts at 0
        .bind(total_days_allocated) // days_available = total initially
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(allocation)
    }

    /// Update usage day allocation after booking
    /// Requirement 7.6: Track used vs available days
    pub async fn update_allocation_usage(
        &self,
        allocation_id: Uuid,
        days_to_add: Decimal,
    ) -> Result<crate::models::booking::UsageDayAllocation, AppError> {
        let allocation = sqlx::query_as::<_, crate::models::booking::UsageDayAllocation>(
            r#"
            UPDATE usage_day_allocations
            SET days_used = days_used + $1,
                days_available = days_available - $1,
                updated_at = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(days_to_add)
        .bind(Utc::now())
        .bind(allocation_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::NotFound("Allocation not found".to_string()))?;

        Ok(allocation)
    }

    /// Release usage days when booking is cancelled
    /// Requirement 7.6: Track used vs available days
    pub async fn release_allocation_usage(
        &self,
        allocation_id: Uuid,
        days_to_release: Decimal,
    ) -> Result<crate::models::booking::UsageDayAllocation, AppError> {
        let allocation = sqlx::query_as::<_, crate::models::booking::UsageDayAllocation>(
            r#"
            UPDATE usage_day_allocations
            SET days_used = days_used - $1,
                days_available = days_available + $1,
                updated_at = $2
            WHERE id = $3
            RETURNING *
            "#,
        )
        .bind(days_to_release)
        .bind(Utc::now())
        .bind(allocation_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::NotFound("Allocation not found".to_string()))?;

        Ok(allocation)
    }

    /// Get usage day allocation by ID
    pub async fn get_allocation(
        &self,
        allocation_id: Uuid,
    ) -> Result<crate::models::booking::UsageDayAllocation, AppError> {
        let allocation = sqlx::query_as::<_, crate::models::booking::UsageDayAllocation>(
            r#"
            SELECT * FROM usage_day_allocations
            WHERE id = $1
            "#,
        )
        .bind(allocation_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::NotFound("Allocation not found".to_string()))?;

        Ok(allocation)
    }

    /// Get all allocations for an asset and year
    pub async fn get_allocations_by_asset_year(
        &self,
        asset_id: Uuid,
        year: i32,
    ) -> Result<Vec<crate::models::booking::UsageDayAllocation>, AppError> {
        let allocations = sqlx::query_as::<_, crate::models::booking::UsageDayAllocation>(
            r#"
            SELECT * FROM usage_day_allocations
            WHERE asset_id = $1 AND allocation_year = $2
            ORDER BY ownership_percentage DESC
            "#,
        )
        .bind(asset_id)
        .bind(year)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(allocations)
    }

    /// Get allocation for a specific user, asset, and year
    pub async fn get_user_allocation(
        &self,
        asset_id: Uuid,
        user_id: Uuid,
        year: i32,
    ) -> Result<Option<crate::models::booking::UsageDayAllocation>, AppError> {
        let allocation = sqlx::query_as::<_, crate::models::booking::UsageDayAllocation>(
            r#"
            SELECT * FROM usage_day_allocations
            WHERE asset_id = $1 AND user_id = $2 AND allocation_year = $3
            "#,
        )
        .bind(asset_id)
        .bind(user_id)
        .bind(year)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(allocation)
    }
}
