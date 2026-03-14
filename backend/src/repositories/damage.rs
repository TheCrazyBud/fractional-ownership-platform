use crate::error::AppError;
use crate::models::damage::*;
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct DamageRepository {
    pool: PgPool,
}

impl DamageRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    // ==================== Damage Reports ====================

    /// Create a new damage report
    pub async fn create_damage_report(
        &self,
        create: CreateDamageReport,
    ) -> Result<DamageReport, AppError> {
        let photos_json = serde_json::to_value(&create.photos)?;

        let report = sqlx::query_as!(
            DamageReport,
            r#"
            INSERT INTO damage_reports (
                asset_id, booking_id, reported_by, damage_type, severity,
                description, estimated_cost, photos, discovery_timestamp
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING 
                id, asset_id, booking_id, reported_by,
                damage_type as "damage_type: DamageType",
                severity as "severity: DamageSeverity",
                description, estimated_cost, photos,
                discovery_timestamp,
                status as "status: DamageStatus",
                created_at, updated_at
            "#,
            create.asset_id,
            create.booking_id,
            create.reported_by,
            create.damage_type as DamageType,
            create.severity as DamageSeverity,
            create.description,
            create.estimated_cost,
            photos_json,
            create.discovery_timestamp
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(report)
    }

    /// Get damage report by ID
    pub async fn get_damage_report(&self, id: Uuid) -> Result<Option<DamageReport>, AppError> {
        let report = sqlx::query_as!(
            DamageReport,
            r#"
            SELECT 
                id, asset_id, booking_id, reported_by,
                damage_type as "damage_type: DamageType",
                severity as "severity: DamageSeverity",
                description, estimated_cost, photos,
                discovery_timestamp,
                status as "status: DamageStatus",
                created_at, updated_at
            FROM damage_reports
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(report)
    }

    /// Get damage reports for an asset
    pub async fn get_asset_damage_reports(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<DamageReport>, AppError> {
        let reports = sqlx::query_as!(
            DamageReport,
            r#"
            SELECT 
                id, asset_id, booking_id, reported_by,
                damage_type as "damage_type: DamageType",
                severity as "severity: DamageSeverity",
                description, estimated_cost, photos,
                discovery_timestamp,
                status as "status: DamageStatus",
                created_at, updated_at
            FROM damage_reports
            WHERE asset_id = $1
            ORDER BY created_at DESC
            "#,
            asset_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(reports)
    }

    /// Get damage reports by status
    pub async fn get_reports_by_status(
        &self,
        status: DamageStatus,
    ) -> Result<Vec<DamageReport>, AppError> {
        let reports = sqlx::query_as!(
            DamageReport,
            r#"
            SELECT 
                id, asset_id, booking_id, reported_by,
                damage_type as "damage_type: DamageType",
                severity as "severity: DamageSeverity",
                description, estimated_cost, photos,
                discovery_timestamp,
                status as "status: DamageStatus",
                created_at, updated_at
            FROM damage_reports
            WHERE status = $1
            ORDER BY created_at DESC
            "#,
            status as DamageStatus
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(reports)
    }

    /// Get damage reports for a user (where they were reported_by or linked to their booking)
    pub async fn get_user_damage_reports(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<DamageReport>, AppError> {
        let reports = sqlx::query_as!(
            DamageReport,
            r#"
            SELECT DISTINCT
                dr.id, dr.asset_id, dr.booking_id, dr.reported_by,
                dr.damage_type as "damage_type: DamageType",
                dr.severity as "severity: DamageSeverity",
                dr.description, dr.estimated_cost, dr.photos,
                dr.discovery_timestamp,
                dr.status as "status: DamageStatus",
                dr.created_at, dr.updated_at
            FROM damage_reports dr
            LEFT JOIN usage_bookings ub ON dr.booking_id = ub.id
            WHERE dr.reported_by = $1 OR ub.user_id = $1
            ORDER BY dr.created_at DESC
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(reports)
    }

    /// Update damage report
    pub async fn update_damage_report(
        &self,
        id: Uuid,
        update: UpdateDamageReport,
    ) -> Result<DamageReport, AppError> {
        let mut query = String::from("UPDATE damage_reports SET updated_at = NOW()");
        let mut params: Vec<String> = vec![];
        let mut param_count = 1;

        if let Some(damage_type) = update.damage_type {
            params.push(format!("damage_type = ${}", param_count));
            param_count += 1;
        }

        if let Some(severity) = update.severity {
            params.push(format!("severity = ${}", param_count));
            param_count += 1;
        }

        if let Some(description) = &update.description {
            params.push(format!("description = ${}", param_count));
            param_count += 1;
        }

        if let Some(estimated_cost) = update.estimated_cost {
            params.push(format!("estimated_cost = ${}", param_count));
            param_count += 1;
        }

        if let Some(photos) = &update.photos {
            params.push(format!("photos = ${}", param_count));
            param_count += 1;
        }

        if let Some(status) = update.status {
            params.push(format!("status = ${}", param_count));
            param_count += 1;
        }

        if !params.is_empty() {
            query.push_str(", ");
            query.push_str(&params.join(", "));
        }

        query.push_str(&format!(" WHERE id = ${} RETURNING *", param_count));

        // For simplicity, we'll use a direct update with all fields
        let photos_json = update.photos.map(|p| serde_json::to_value(&p).unwrap());

        let report = sqlx::query_as!(
            DamageReport,
            r#"
            UPDATE damage_reports
            SET 
                damage_type = COALESCE($1, damage_type),
                severity = COALESCE($2, severity),
                description = COALESCE($3, description),
                estimated_cost = COALESCE($4, estimated_cost),
                photos = COALESCE($5, photos),
                status = COALESCE($6, status),
                updated_at = NOW()
            WHERE id = $7
            RETURNING 
                id, asset_id, booking_id, reported_by,
                damage_type as "damage_type: DamageType",
                severity as "severity: DamageSeverity",
                description, estimated_cost, photos,
                discovery_timestamp,
                status as "status: DamageStatus",
                created_at, updated_at
            "#,
            update.damage_type as Option<DamageType>,
            update.severity as Option<DamageSeverity>,
            update.description,
            update.estimated_cost,
            photos_json,
            update.status as Option<DamageStatus>,
            id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(report)
    }

    // ==================== Investigations ====================

    /// Create investigation
    pub async fn create_investigation(
        &self,
        create: CreateInvestigation,
    ) -> Result<DamageInvestigation, AppError> {
        let investigation = sqlx::query_as!(
            DamageInvestigation,
            r#"
            INSERT INTO damage_investigations (
                damage_report_id, investigator_id, investigation_notes
            )
            VALUES ($1, $2, $3)
            RETURNING 
                id, damage_report_id, investigator_id,
                investigation_notes, evidence_collected,
                liability_score,
                recommended_liability as "recommended_liability: LiabilityType",
                investigation_completed_at, created_at, updated_at
            "#,
            create.damage_report_id,
            create.investigator_id,
            create.investigation_notes
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(investigation)
    }

    /// Get investigation by damage report ID
    pub async fn get_investigation_by_report(
        &self,
        damage_report_id: Uuid,
    ) -> Result<Option<DamageInvestigation>, AppError> {
        let investigation = sqlx::query_as!(
            DamageInvestigation,
            r#"
            SELECT 
                id, damage_report_id, investigator_id,
                investigation_notes, evidence_collected,
                liability_score,
                recommended_liability as "recommended_liability: LiabilityType",
                investigation_completed_at, created_at, updated_at
            FROM damage_investigations
            WHERE damage_report_id = $1
            "#,
            damage_report_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(investigation)
    }

    /// Update investigation
    pub async fn update_investigation(
        &self,
        id: Uuid,
        update: UpdateInvestigation,
    ) -> Result<DamageInvestigation, AppError> {
        let evidence_json = update.evidence_collected.map(|e| serde_json::to_value(&e).unwrap());

        let investigation = sqlx::query_as!(
            DamageInvestigation,
            r#"
            UPDATE damage_investigations
            SET 
                investigation_notes = COALESCE($1, investigation_notes),
                evidence_collected = COALESCE($2, evidence_collected),
                liability_score = COALESCE($3, liability_score),
                recommended_liability = COALESCE($4, recommended_liability),
                updated_at = NOW()
            WHERE id = $5
            RETURNING 
                id, damage_report_id, investigator_id,
                investigation_notes, evidence_collected,
                liability_score,
                recommended_liability as "recommended_liability: LiabilityType",
                investigation_completed_at, created_at, updated_at
            "#,
            update.investigation_notes,
            evidence_json,
            update.liability_score,
            update.recommended_liability as Option<LiabilityType>,
            id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(investigation)
    }

    /// Complete investigation
    pub async fn complete_investigation(&self, id: Uuid) -> Result<DamageInvestigation, AppError> {
        let investigation = sqlx::query_as!(
            DamageInvestigation,
            r#"
            UPDATE damage_investigations
            SET 
                investigation_completed_at = NOW(),
                updated_at = NOW()
            WHERE id = $1
            RETURNING 
                id, damage_report_id, investigator_id,
                investigation_notes, evidence_collected,
                liability_score,
                recommended_liability as "recommended_liability: LiabilityType",
                investigation_completed_at, created_at, updated_at
            "#,
            id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(investigation)
    }

    /// Update investigation with liability score and recommendation
    /// Used by background liability calculator job
    pub async fn update_investigation_liability(
        &self,
        id: Uuid,
        liability_score: i32,
        recommended_liability: LiabilityType,
    ) -> Result<DamageInvestigation, AppError> {
        let investigation = sqlx::query_as!(
            DamageInvestigation,
            r#"
            UPDATE damage_investigations
            SET 
                liability_score = $1,
                recommended_liability = $2,
                updated_at = NOW()
            WHERE id = $3
            RETURNING 
                id, damage_report_id, investigator_id,
                investigation_notes, evidence_collected,
                liability_score,
                recommended_liability as "recommended_liability: LiabilityType",
                investigation_completed_at, created_at, updated_at
            "#,
            liability_score,
            recommended_liability as LiabilityType,
            id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(investigation)
    }

    // ==================== Liability Allocations ====================

    /// Create liability allocation
    pub async fn create_liability_allocation(
        &self,
        create: CreateLiabilityAllocation,
    ) -> Result<DamageLiabilityAllocation, AppError> {
        let allocation = sqlx::query_as!(
            DamageLiabilityAllocation,
            r#"
            INSERT INTO damage_liability_allocations (
                damage_report_id, user_id, liability_percentage,
                amount_owed, payment_plan_months, due_date
            )
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING 
                id, damage_report_id, user_id,
                liability_percentage, amount_owed, amount_paid,
                payment_status as "payment_status: PaymentStatus",
                payment_plan_months, due_date,
                created_at, updated_at
            "#,
            create.damage_report_id,
            create.user_id,
            create.liability_percentage,
            create.amount_owed,
            create.payment_plan_months,
            create.due_date
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(allocation)
    }

    /// Get allocations for a damage report
    pub async fn get_allocations_by_report(
        &self,
        damage_report_id: Uuid,
    ) -> Result<Vec<DamageLiabilityAllocation>, AppError> {
        let allocations = sqlx::query_as!(
            DamageLiabilityAllocation,
            r#"
            SELECT 
                id, damage_report_id, user_id,
                liability_percentage, amount_owed, amount_paid,
                payment_status as "payment_status: PaymentStatus",
                payment_plan_months, due_date,
                created_at, updated_at
            FROM damage_liability_allocations
            WHERE damage_report_id = $1
            ORDER BY liability_percentage DESC
            "#,
            damage_report_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(allocations)
    }

    /// Get allocations for a user
    pub async fn get_user_allocations(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<DamageLiabilityAllocation>, AppError> {
        let allocations = sqlx::query_as!(
            DamageLiabilityAllocation,
            r#"
            SELECT 
                id, damage_report_id, user_id,
                liability_percentage, amount_owed, amount_paid,
                payment_status as "payment_status: PaymentStatus",
                payment_plan_months, due_date,
                created_at, updated_at
            FROM damage_liability_allocations
            WHERE user_id = $1
            ORDER BY created_at DESC
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(allocations)
    }

    /// Record payment for allocation
    pub async fn record_payment(
        &self,
        id: Uuid,
        amount: rust_decimal::Decimal,
    ) -> Result<DamageLiabilityAllocation, AppError> {
        let allocation = sqlx::query_as!(
            DamageLiabilityAllocation,
            r#"
            UPDATE damage_liability_allocations
            SET 
                amount_paid = amount_paid + $1,
                payment_status = CASE 
                    WHEN amount_paid + $1 >= amount_owed THEN 'PAID'
                    WHEN amount_paid + $1 > 0 THEN 'PARTIAL'
                    ELSE payment_status
                END,
                updated_at = NOW()
            WHERE id = $2
            RETURNING 
                id, damage_report_id, user_id,
                liability_percentage, amount_owed, amount_paid,
                payment_status as "payment_status: PaymentStatus",
                payment_plan_months, due_date,
                created_at, updated_at
            "#,
            amount,
            id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(allocation)
    }

    // ==================== Security Deposits ====================

    /// Create security deposit
    pub async fn create_security_deposit(
        &self,
        create: CreateSecurityDeposit,
    ) -> Result<SecurityDeposit, AppError> {
        let deposit = sqlx::query_as!(
            SecurityDeposit,
            r#"
            INSERT INTO security_deposits (
                booking_id, user_id, asset_id, deposit_amount
            )
            VALUES ($1, $2, $3, $4)
            RETURNING 
                id, booking_id, user_id, asset_id,
                deposit_amount,
                status as "status: DepositStatus",
                held_at, released_at, applied_to_damage_id,
                refund_transaction_hash, created_at, updated_at
            "#,
            create.booking_id,
            create.user_id,
            create.asset_id,
            create.deposit_amount
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(deposit)
    }

    /// Get deposit by booking ID
    pub async fn get_deposit_by_booking(
        &self,
        booking_id: Uuid,
    ) -> Result<Option<SecurityDeposit>, AppError> {
        let deposit = sqlx::query_as!(
            SecurityDeposit,
            r#"
            SELECT 
                id, booking_id, user_id, asset_id,
                deposit_amount,
                status as "status: DepositStatus",
                held_at, released_at, applied_to_damage_id,
                refund_transaction_hash, created_at, updated_at
            FROM security_deposits
            WHERE booking_id = $1
            "#,
            booking_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(deposit)
    }

    /// Apply deposit to damage
    pub async fn apply_deposit_to_damage(
        &self,
        deposit_id: Uuid,
        damage_report_id: Uuid,
    ) -> Result<SecurityDeposit, AppError> {
        let deposit = sqlx::query_as!(
            SecurityDeposit,
            r#"
            UPDATE security_deposits
            SET 
                status = 'APPLIED',
                applied_to_damage_id = $1,
                released_at = NOW(),
                updated_at = NOW()
            WHERE id = $2
            RETURNING 
                id, booking_id, user_id, asset_id,
                deposit_amount,
                status as "status: DepositStatus",
                held_at, released_at, applied_to_damage_id,
                refund_transaction_hash, created_at, updated_at
            "#,
            damage_report_id,
            deposit_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(deposit)
    }

    /// Release deposit
    pub async fn release_deposit(
        &self,
        deposit_id: Uuid,
        transaction_hash: Option<String>,
    ) -> Result<SecurityDeposit, AppError> {
        let deposit = sqlx::query_as!(
            SecurityDeposit,
            r#"
            UPDATE security_deposits
            SET 
                status = 'REFUNDED',
                released_at = NOW(),
                refund_transaction_hash = $1,
                updated_at = NOW()
            WHERE id = $2
            RETURNING 
                id, booking_id, user_id, asset_id,
                deposit_amount,
                status as "status: DepositStatus",
                held_at, released_at, applied_to_damage_id,
                refund_transaction_hash, created_at, updated_at
            "#,
            transaction_hash,
            deposit_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(deposit)
    }

    /// Get deposit by ID
    pub async fn get_deposit_by_id(
        &self,
        deposit_id: Uuid,
    ) -> Result<Option<SecurityDeposit>, AppError> {
        let deposit = sqlx::query_as!(
            SecurityDeposit,
            r#"
            SELECT 
                id, booking_id, user_id, asset_id,
                deposit_amount,
                status as "status: DepositStatus",
                held_at, released_at, applied_to_damage_id,
                refund_transaction_hash, created_at, updated_at
            FROM security_deposits
            WHERE id = $1
            "#,
            deposit_id
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(deposit)
    }

    /// Get deposits by status
    pub async fn get_deposits_by_status(
        &self,
        status: DepositStatus,
    ) -> Result<Vec<SecurityDeposit>, AppError> {
        let deposits = sqlx::query_as!(
            SecurityDeposit,
            r#"
            SELECT 
                id, booking_id, user_id, asset_id,
                deposit_amount,
                status as "status: DepositStatus",
                held_at, released_at, applied_to_damage_id,
                refund_transaction_hash, created_at, updated_at
            FROM security_deposits
            WHERE status = $1
            ORDER BY held_at ASC
            "#,
            status as DepositStatus
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(deposits)
    }

    /// Get user's security deposits
    pub async fn get_user_deposits(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<SecurityDeposit>, AppError> {
        let deposits = sqlx::query_as!(
            SecurityDeposit,
            r#"
            SELECT 
                id, booking_id, user_id, asset_id,
                deposit_amount,
                status as "status: DepositStatus",
                held_at, released_at, applied_to_damage_id,
                refund_transaction_hash, created_at, updated_at
            FROM security_deposits
            WHERE user_id = $1
            ORDER BY created_at DESC
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(deposits)
    }
}
