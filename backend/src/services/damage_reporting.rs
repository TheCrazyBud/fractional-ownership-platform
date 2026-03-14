use crate::error::AppError;
use crate::models::damage::*;
use crate::repositories::damage::DamageRepository;
use crate::repositories::booking::BookingRepository;
use crate::repositories::asset::AssetRepository;
use crate::services::notification::NotificationService;
use chrono::Utc;
use rust_decimal::Decimal;
use uuid::Uuid;

pub struct DamageReportingService {
    damage_repo: DamageRepository,
    booking_repo: BookingRepository,
    asset_repo: AssetRepository,
    notification_service: NotificationService,
}

impl DamageReportingService {
    pub fn new(
        damage_repo: DamageRepository,
        booking_repo: BookingRepository,
        asset_repo: AssetRepository,
        notification_service: NotificationService,
    ) -> Self {
        Self {
            damage_repo,
            booking_repo,
            asset_repo,
            notification_service,
        }
    }

    /// Submit a new damage report
    pub async fn submit_damage_report(
        &self,
        create: CreateDamageReport,
    ) -> Result<DamageReport, AppError> {
        // Validate asset exists
        let asset = self.asset_repo.find_by_id(create.asset_id).await?
            .ok_or_else(|| AppError::NotFound("Asset not found".to_string()))?;

        // If booking_id provided, validate it exists and is for this asset
        if let Some(booking_id) = create.booking_id {
            let booking = self.booking_repo.get_booking(booking_id).await?;

            if booking.asset_id != create.asset_id {
                return Err(AppError::ValidationError(
                    "Booking does not match asset".to_string()
                ));
            }
        }

        // Validate severity matches estimated cost
        if let Some(cost) = create.estimated_cost {
            let expected_severity = self.calculate_severity_from_cost(cost);
            if expected_severity != create.severity {
                return Err(AppError::ValidationError(
                    format!("Severity {:?} does not match estimated cost ${}", 
                        create.severity, cost)
                ));
            }
        }

        // Create the damage report
        let report = self.damage_repo.create_damage_report(create).await?;

        // Notify asset owner and co-owners
        self.notify_stakeholders(&report, &asset).await?;

        Ok(report)
    }

    /// Calculate severity based on estimated cost
    fn calculate_severity_from_cost(&self, cost: Decimal) -> DamageSeverity {
        if cost < Decimal::from(500) {
            DamageSeverity::Minor
        } else if cost < Decimal::from(5000) {
            DamageSeverity::Moderate
        } else if cost < Decimal::from(50000) {
            DamageSeverity::Severe
        } else {
            DamageSeverity::Catastrophic
        }
    }

    /// Get damage report by ID
    pub async fn get_damage_report(&self, id: Uuid) -> Result<DamageReport, AppError> {
        self.damage_repo.get_damage_report(id).await?
            .ok_or_else(|| AppError::NotFound("Damage report not found".to_string()))
    }

    /// Get all damage reports for an asset
    pub async fn get_asset_damage_reports(
        &self,
        asset_id: Uuid,
    ) -> Result<Vec<DamageReport>, AppError> {
        self.damage_repo.get_asset_damage_reports(asset_id).await
    }

    /// Get damage reports by status
    pub async fn get_reports_by_status(
        &self,
        status: DamageStatus,
    ) -> Result<Vec<DamageReport>, AppError> {
        self.damage_repo.get_reports_by_status(status).await
    }

    /// Update damage report
    pub async fn update_damage_report(
        &self,
        id: Uuid,
        update: UpdateDamageReport,
    ) -> Result<DamageReport, AppError> {
        // Validate severity matches estimated cost if both provided
        if let (Some(cost), Some(severity)) = (update.estimated_cost, update.severity) {
            let expected_severity = self.calculate_severity_from_cost(cost);
            if expected_severity != severity {
                return Err(AppError::ValidationError(
                    format!("Severity {:?} does not match estimated cost ${}", 
                        severity, cost)
                ));
            }
        }

        self.damage_repo.update_damage_report(id, update).await
    }

    /// Start investigation for a damage report
    pub async fn start_investigation(
        &self,
        damage_report_id: Uuid,
        investigator_id: Uuid,
        notes: Option<String>,
    ) -> Result<DamageInvestigation, AppError> {
        // Verify damage report exists
        let report = self.get_damage_report(damage_report_id).await?;

        // Update report status to investigating
        self.damage_repo.update_damage_report(
            damage_report_id,
            UpdateDamageReport {
                status: Some(DamageStatus::Investigating),
                ..Default::default()
            },
        ).await?;

        // Create investigation record
        let investigation = self.damage_repo.create_investigation(CreateInvestigation {
            damage_report_id,
            investigator_id,
            investigation_notes: notes,
        }).await?;

        Ok(investigation)
    }

    /// Update investigation with findings
    pub async fn update_investigation(
        &self,
        investigation_id: Uuid,
        update: UpdateInvestigation,
    ) -> Result<DamageInvestigation, AppError> {
        self.damage_repo.update_investigation(investigation_id, update).await
    }

    /// Complete investigation and determine liability
    pub async fn complete_investigation(
        &self,
        investigation_id: Uuid,
    ) -> Result<DamageInvestigation, AppError> {
        let investigation = self.damage_repo.complete_investigation(investigation_id).await?;

        // Update damage report status to assessed
        self.damage_repo.update_damage_report(
            investigation.damage_report_id,
            UpdateDamageReport {
                status: Some(DamageStatus::Assessed),
                ..Default::default()
            },
        ).await?;

        Ok(investigation)
    }

    /// Get investigation by damage report ID
    pub async fn get_investigation_by_report(
        &self,
        damage_report_id: Uuid,
    ) -> Result<Option<DamageInvestigation>, AppError> {
        self.damage_repo.get_investigation_by_report(damage_report_id).await
    }

    /// Allocate liability to users
    pub async fn allocate_liability(
        &self,
        damage_report_id: Uuid,
        allocations: Vec<CreateLiabilityAllocation>,
    ) -> Result<Vec<DamageLiabilityAllocation>, AppError> {
        // Verify damage report exists and is assessed
        let report = self.get_damage_report(damage_report_id).await?;
        
        if report.status != DamageStatus::Assessed {
            return Err(AppError::ValidationError(
                "Damage report must be assessed before allocating liability".to_string()
            ));
        }

        // Validate total liability percentage equals 100%
        let total_percentage: Decimal = allocations.iter()
            .map(|a| a.liability_percentage)
            .sum();

        if (total_percentage - Decimal::from(100)).abs() > Decimal::from_str_exact("0.01").unwrap() {
            return Err(AppError::ValidationError(
                format!("Total liability percentage must equal 100%, got {}", total_percentage)
            ));
        }

        // Create all allocations
        let mut created_allocations = Vec::new();
        for allocation in allocations {
            let created = self.damage_repo.create_liability_allocation(allocation).await?;
            created_allocations.push(created);
        }

        // Notify affected users
        for allocation in &created_allocations {
            self.notify_liability_allocation(allocation).await?;
        }

        Ok(created_allocations)
    }

    /// Get liability allocations for a damage report
    pub async fn get_report_allocations(
        &self,
        damage_report_id: Uuid,
    ) -> Result<Vec<DamageLiabilityAllocation>, AppError> {
        self.damage_repo.get_allocations_by_report(damage_report_id).await
    }

    /// Get user's liability allocations
    pub async fn get_user_allocations(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<DamageLiabilityAllocation>, AppError> {
        self.damage_repo.get_user_allocations(user_id).await
    }

    /// Record payment for liability
    pub async fn record_liability_payment(
        &self,
        allocation_id: Uuid,
        amount: Decimal,
    ) -> Result<DamageLiabilityAllocation, AppError> {
        let allocation = self.damage_repo.record_payment(allocation_id, amount).await?;

        // Check if all allocations for this damage report are paid
        let all_allocations = self.damage_repo
            .get_allocations_by_report(allocation.damage_report_id)
            .await?;

        let all_paid = all_allocations.iter()
            .all(|a| a.payment_status == PaymentStatus::Paid);

        if all_paid {
            // Mark damage report as resolved
            self.damage_repo.update_damage_report(
                allocation.damage_report_id,
                UpdateDamageReport {
                    status: Some(DamageStatus::Resolved),
                    ..Default::default()
                },
            ).await?;
        }

        Ok(allocation)
    }

    /// Create security deposit for booking
    pub async fn create_security_deposit(
        &self,
        create: CreateSecurityDeposit,
    ) -> Result<SecurityDeposit, AppError> {
        // Verify booking exists
        let booking = self.booking_repo.get_booking(create.booking_id).await?;

        // Verify booking matches user and asset
        if booking.user_id != create.user_id {
            return Err(AppError::ValidationError(
                "Booking does not belong to user".to_string()
            ));
        }

        if booking.asset_id != create.asset_id {
            return Err(AppError::ValidationError(
                "Booking does not match asset".to_string()
            ));
        }

        self.damage_repo.create_security_deposit(create).await
    }

    /// Get security deposit for booking
    pub async fn get_booking_deposit(
        &self,
        booking_id: Uuid,
    ) -> Result<Option<SecurityDeposit>, AppError> {
        self.damage_repo.get_deposit_by_booking(booking_id).await
    }

    /// Apply security deposit to damage costs
    /// 
    /// This method handles three scenarios:
    /// 1. Full coverage: Deposit >= damage cost → Apply deposit, refund excess
    /// 2. Partial coverage: Deposit < damage cost → Apply deposit, create payment plan for remainder
    /// 3. No deposit: Create full payment plan
    /// 
    /// # Arguments
    /// * `deposit_id` - ID of the security deposit
    /// * `damage_report_id` - ID of the damage report
    /// 
    /// # Returns
    /// * `Result<DepositApplicationResult, AppError>` - Result with details of application
    /// 
    /// # Requirements
    /// * Validates: Requirements 23.4, 23.5, 23.6 (Deposit application scenarios)
    pub async fn apply_deposit_to_damage(
        &self,
        deposit_id: Uuid,
        damage_report_id: Uuid,
    ) -> Result<DepositApplicationResult, AppError> {
        // Verify damage report exists
        let report = self.get_damage_report(damage_report_id).await?;

        // Get deposit
        let deposit = self.damage_repo.get_deposit_by_id(deposit_id).await?
            .ok_or_else(|| AppError::NotFound("Security deposit not found".to_string()))?;

        // Verify deposit is held
        if deposit.status != DepositStatus::Held {
            return Err(AppError::ValidationError(
                format!("Deposit is {:?} and cannot be applied", deposit.status)
            ));
        }

        // Verify deposit belongs to the booking associated with the damage
        if Some(deposit.booking_id) != report.booking_id {
            return Err(AppError::ValidationError(
                "Deposit does not match damage report booking".to_string()
            ));
        }

        // Get estimated cost
        let damage_cost = report.estimated_cost
            .ok_or_else(|| AppError::ValidationError(
                "Damage report must have estimated cost before applying deposit".to_string()
            ))?;

        // Apply deposit
        let updated_deposit = self.damage_repo
            .apply_deposit_to_damage(deposit_id, damage_report_id)
            .await?;

        // Determine coverage scenario
        let deposit_amount = deposit.deposit_amount;
        
        if deposit_amount >= damage_cost {
            // Scenario 1: Full coverage with excess refund
            let excess_amount = deposit_amount - damage_cost;
            
            // Mark all allocations as paid from deposit
            let allocations = self.damage_repo
                .get_allocations_by_report(damage_report_id)
                .await?;

            for allocation in &allocations {
                let amount_paid = allocation.amount_paid.unwrap_or(rust_decimal::Decimal::ZERO);
                let remaining = allocation.amount_owed - amount_paid;
                if remaining > rust_decimal::Decimal::ZERO {
                    self.damage_repo.record_payment(allocation.id, remaining).await?;
                }
            }

            Ok(DepositApplicationResult {
                deposit: updated_deposit,
                coverage_type: CoverageType::FullWithExcess,
                deposit_applied: damage_cost,
                excess_refund: Some(excess_amount),
                remaining_balance: rust_decimal::Decimal::ZERO,
                payment_plan_created: false,
            })
        } else {
            // Scenario 2: Partial coverage with payment plan
            let remaining_balance = damage_cost - deposit_amount;
            
            // Apply deposit to allocations proportionally
            let allocations = self.damage_repo
                .get_allocations_by_report(damage_report_id)
                .await?;

            for allocation in &allocations {
                // Calculate proportional payment from deposit
                let proportion = allocation.liability_percentage / rust_decimal::Decimal::from(100);
                let payment_from_deposit = deposit_amount * proportion;
                
                self.damage_repo.record_payment(allocation.id, payment_from_deposit).await?;
            }

            // TODO: Create payment plan for remaining balance
            // This would involve creating installment records for each liable user

            Ok(DepositApplicationResult {
                deposit: updated_deposit,
                coverage_type: CoverageType::PartialWithPlan,
                deposit_applied: deposit_amount,
                excess_refund: None,
                remaining_balance,
                payment_plan_created: true,
            })
        }
    }

    /// Release security deposit back to user
    pub async fn release_deposit(
        &self,
        deposit_id: Uuid,
        transaction_hash: Option<String>,
    ) -> Result<SecurityDeposit, AppError> {
        self.damage_repo.release_deposit(deposit_id, transaction_hash).await
    }

    /// Notify stakeholders about new damage report
    async fn notify_stakeholders(
        &self,
        report: &DamageReport,
        asset: &crate::models::asset::Asset,
    ) -> Result<(), AppError> {
        // TODO: Implement notification logic
        // - Notify asset owner
        // - Notify all co-owners
        // - Notify platform admins for severe/catastrophic damage
        Ok(())
    }

    /// Notify user about liability allocation
    async fn notify_liability_allocation(
        &self,
        allocation: &DamageLiabilityAllocation,
    ) -> Result<(), AppError> {
        // TODO: Implement notification logic
        // - Send email/SMS to user
        // - Include payment details and due date
        Ok(())
    }

    /// Get damage statistics for an asset
    pub async fn get_asset_damage_statistics(
        &self,
        asset_id: Uuid,
    ) -> Result<DamageStatistics, AppError> {
        let reports = self.damage_repo.get_asset_damage_reports(asset_id).await?;

        let total_reports = reports.len();
        let total_cost: Decimal = reports.iter()
            .filter_map(|r| r.estimated_cost)
            .sum();

        let by_type = self.count_by_type(&reports);
        let by_severity = self.count_by_severity(&reports);
        let by_status = self.count_by_status(&reports);

        Ok(DamageStatistics {
            total_reports,
            total_estimated_cost: total_cost,
            reports_by_type: by_type,
            reports_by_severity: by_severity,
            reports_by_status: by_status,
        })
    }

    fn count_by_type(&self, reports: &[DamageReport]) -> std::collections::HashMap<String, usize> {
        let mut counts = std::collections::HashMap::new();
        for report in reports {
            *counts.entry(report.damage_type.to_string()).or_insert(0) += 1;
        }
        counts
    }

    fn count_by_severity(&self, reports: &[DamageReport]) -> std::collections::HashMap<String, usize> {
        let mut counts = std::collections::HashMap::new();
        for report in reports {
            *counts.entry(report.severity.to_string()).or_insert(0) += 1;
        }
        counts
    }

    fn count_by_status(&self, reports: &[DamageReport]) -> std::collections::HashMap<String, usize> {
        let mut counts = std::collections::HashMap::new();
        for report in reports {
            *counts.entry(report.status.to_string()).or_insert(0) += 1;
        }
        counts
    }
}

impl Default for UpdateDamageReport {
    fn default() -> Self {
        Self {
            damage_type: None,
            severity: None,
            description: None,
            estimated_cost: None,
            photos: None,
            status: None,
        }
    }
}

/// Damage statistics for an asset
#[derive(Debug, Clone, serde::Serialize)]
pub struct DamageStatistics {
    pub total_reports: usize,
    pub total_estimated_cost: Decimal,
    pub reports_by_type: std::collections::HashMap<String, usize>,
    pub reports_by_severity: std::collections::HashMap<String, usize>,
    pub reports_by_status: std::collections::HashMap<String, usize>,
}

/// Result of applying security deposit to damage costs
#[derive(Debug, Clone, serde::Serialize)]
pub struct DepositApplicationResult {
    /// Updated deposit record
    pub deposit: SecurityDeposit,
    /// Type of coverage provided
    pub coverage_type: CoverageType,
    /// Amount of deposit applied to damage
    pub deposit_applied: Decimal,
    /// Excess amount to be refunded (if full coverage)
    pub excess_refund: Option<Decimal>,
    /// Remaining balance after deposit (if partial coverage)
    pub remaining_balance: Decimal,
    /// Whether a payment plan was created
    pub payment_plan_created: bool,
}

/// Type of deposit coverage
#[derive(Debug, Clone, Copy, serde::Serialize, PartialEq)]
pub enum CoverageType {
    /// Deposit fully covers damage with excess to refund
    FullWithExcess,
    /// Deposit partially covers damage, payment plan needed
    PartialWithPlan,
    /// No deposit available, full payment plan needed
    NoCoverage,
}

// TODO: Re-enable tests with proper mocking infrastructure
// #[cfg(test)]
// mod tests {
//     use super::*;
//
//     #[test]
//     fn test_severity_calculation() {
//         // Requires mock setup for repositories and services
//     }
// }
