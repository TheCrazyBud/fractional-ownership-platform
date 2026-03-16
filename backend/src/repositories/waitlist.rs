use crate::error::AppError;
use crate::models::waitlist::{
    WaitlistEntry, CreateWaitlistRequest, WaitlistAnalytics, SignupsByDate,
    SignupsBySource, SignupsByInvestorType, InterestCount,
};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

/// Repository for waitlist-related database operations
#[derive(Clone)]
pub struct WaitlistRepository {
    pool: PgPool,
}

impl WaitlistRepository {
    /// Create a new waitlist repository
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Create a new waitlist entry
    pub async fn create(
        &self,
        request: &CreateWaitlistRequest,
        ip_address: Option<String>,
        user_agent: Option<String>,
    ) -> Result<WaitlistEntry, AppError> {
        let utm_params_json = request.utm_params.as_ref().map(|params| {
            serde_json::to_value(params).unwrap_or(serde_json::Value::Null)
        });

        let entry = sqlx::query_as::<_, WaitlistEntry>(
            r#"
            INSERT INTO waitlist_entries (
                email, full_name, investor_type, interests, referral_source,
                ip_address, user_agent, utm_params, status, created_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'pending', $9)
            RETURNING *
            "#,
        )
        .bind(&request.email)
        .bind(&request.full_name)
        .bind(&request.investor_type)
        .bind(&request.interests)
        .bind(&request.referral_source)
        .bind(ip_address)
        .bind(user_agent)
        .bind(utm_params_json)
        .bind(Utc::now())
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            if e.to_string().contains("waitlist_entries_email_unique") {
                AppError::ConflictError("Email already registered in waitlist".to_string())
            } else {
                AppError::DatabaseError(e.to_string())
            }
        })?;

        Ok(entry)
    }

    /// Check if email already exists in waitlist
    pub async fn email_exists(&self, email: &str) -> Result<bool, AppError> {
        let result = sqlx::query_scalar::<_, bool>(
            r#"
            SELECT EXISTS(SELECT 1 FROM waitlist_entries WHERE LOWER(email) = LOWER($1))
            "#,
        )
        .bind(email)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(result)
    }

    /// Find waitlist entry by ID
    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<WaitlistEntry>, AppError> {
        let entry = sqlx::query_as::<_, WaitlistEntry>(
            r#"
            SELECT * FROM waitlist_entries WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(entry)
    }

    /// Find waitlist entry by email
    pub async fn find_by_email(&self, email: &str) -> Result<Option<WaitlistEntry>, AppError> {
        let entry = sqlx::query_as::<_, WaitlistEntry>(
            r#"
            SELECT * FROM waitlist_entries WHERE LOWER(email) = LOWER($1)
            "#,
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(entry)
    }

    /// Update waitlist entry status
    pub async fn update_status(
        &self,
        id: Uuid,
        status: &str,
    ) -> Result<WaitlistEntry, AppError> {
        let now = Utc::now();
        
        // Determine which timestamp to update based on status
        let entry = match status {
            "confirmed" => {
                sqlx::query_as::<_, WaitlistEntry>(
                    r#"
                    UPDATE waitlist_entries
                    SET status = $1, confirmed_at = $2
                    WHERE id = $3
                    RETURNING *
                    "#,
                )
                .bind(status)
                .bind(now)
                .bind(id)
                .fetch_one(&self.pool)
                .await
            }
            "invited" => {
                sqlx::query_as::<_, WaitlistEntry>(
                    r#"
                    UPDATE waitlist_entries
                    SET status = $1, invited_at = $2
                    WHERE id = $3
                    RETURNING *
                    "#,
                )
                .bind(status)
                .bind(now)
                .bind(id)
                .fetch_one(&self.pool)
                .await
            }
            "converted" => {
                sqlx::query_as::<_, WaitlistEntry>(
                    r#"
                    UPDATE waitlist_entries
                    SET status = $1, converted_at = $2
                    WHERE id = $3
                    RETURNING *
                    "#,
                )
                .bind(status)
                .bind(now)
                .bind(id)
                .fetch_one(&self.pool)
                .await
            }
            _ => {
                sqlx::query_as::<_, WaitlistEntry>(
                    r#"
                    UPDATE waitlist_entries
                    SET status = $1
                    WHERE id = $2
                    RETURNING *
                    "#,
                )
                .bind(status)
                .bind(id)
                .fetch_one(&self.pool)
                .await
            }
        }
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(entry)
    }

    /// Get all waitlist entries with pagination
    pub async fn list(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<WaitlistEntry>, AppError> {
        let entries = sqlx::query_as::<_, WaitlistEntry>(
            r#"
            SELECT * FROM waitlist_entries
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(entries)
    }

    /// Get waitlist entries by status
    pub async fn list_by_status(
        &self,
        status: &str,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<WaitlistEntry>, AppError> {
        let entries = sqlx::query_as::<_, WaitlistEntry>(
            r#"
            SELECT * FROM waitlist_entries
            WHERE status = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(status)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(entries)
    }

    /// Get total count of waitlist entries
    pub async fn count(&self) -> Result<i64, AppError> {
        let count = sqlx::query_scalar::<_, i64>(
            r#"
            SELECT COUNT(*) FROM waitlist_entries
            "#,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(count)
    }

    /// Get waitlist analytics
    pub async fn get_analytics(&self) -> Result<WaitlistAnalytics, AppError> {
        // Total signups
        let total_signups = self.count().await?;

        // Signups by date (last 30 days)
        let signups_by_date = sqlx::query_as::<_, SignupsByDate>(
            r#"
            SELECT 
                DATE(created_at) as date,
                COUNT(*) as count
            FROM waitlist_entries
            WHERE created_at >= NOW() - INTERVAL '30 days'
            GROUP BY DATE(created_at)
            ORDER BY date DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .into_iter()
        .map(|row| SignupsByDate {
            date: row.date,
            count: row.count,
        })
        .collect();

        // Signups by source
        let signups_by_source = sqlx::query_as::<_, SignupsBySource>(
            r#"
            SELECT 
                COALESCE(referral_source, 'Direct') as source,
                COUNT(*) as count
            FROM waitlist_entries
            GROUP BY referral_source
            ORDER BY count DESC
            LIMIT 10
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .into_iter()
        .map(|row| SignupsBySource {
            source: row.source,
            count: row.count,
        })
        .collect();

        // Signups by investor type
        let signups_by_investor_type = sqlx::query_as::<_, SignupsByInvestorType>(
            r#"
            SELECT 
                investor_type,
                COUNT(*) as count
            FROM waitlist_entries
            GROUP BY investor_type
            ORDER BY count DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .into_iter()
        .map(|row| SignupsByInvestorType {
            investor_type: row.investor_type,
            count: row.count,
        })
        .collect();

        // Conversion rate
        let converted_count = sqlx::query_scalar::<_, i64>(
            r#"
            SELECT COUNT(*) FROM waitlist_entries WHERE status = 'converted'
            "#,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        let conversion_rate = if total_signups > 0 {
            (converted_count as f64 / total_signups as f64) * 100.0
        } else {
            0.0
        };

        // Top interests
        let top_interests = sqlx::query_as::<_, InterestCount>(
            r#"
            SELECT 
                UNNEST(interests) as interest,
                COUNT(*) as count
            FROM waitlist_entries
            GROUP BY interest
            ORDER BY count DESC
            LIMIT 10
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .into_iter()
        .map(|row| InterestCount {
            interest: row.interest,
            count: row.count,
        })
        .collect();

        Ok(WaitlistAnalytics {
            total_signups,
            signups_by_date,
            signups_by_source,
            signups_by_investor_type,
            conversion_rate,
            top_interests,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Note: These tests require a test database connection
    // They are marked as ignored by default
    
    #[tokio::test]
    #[ignore]
    async fn test_create_waitlist_entry() {
        // Test implementation would go here
    }

    #[tokio::test]
    #[ignore]
    async fn test_email_exists() {
        // Test implementation would go here
    }

    #[tokio::test]
    #[ignore]
    async fn test_duplicate_email_prevention() {
        // Test implementation would go here
    }
}
