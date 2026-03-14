use crate::error::AppError;
use crate::models::damage::*;
use crate::services::damage_reporting::DamageReportingService;
use crate::services::liability_scoring::LiabilityScoringService;
use crate::services::deposit_calculation::DepositCalculationService;
use crate::services::deposit_lifecycle::DepositLifecycleService;
use crate::services::deposit_payment::DepositPaymentService;
use actix_web::{web, HttpResponse};
use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Submit damage report request
#[derive(Debug, Deserialize)]
pub struct SubmitDamageReportRequest {
    pub asset_id: Uuid,
    pub booking_id: Option<Uuid>,
    pub damage_type: DamageType,
    pub severity: DamageSeverity,
    pub description: String,
    pub estimated_cost: Option<Decimal>,
    pub photos: Vec<String>,
    pub discovery_timestamp: NaiveDateTime,
}

/// Submit a new damage report
pub async fn submit_damage_report(
    user_id: web::ReqData<Uuid>,
    request: web::Json<SubmitDamageReportRequest>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    let create = CreateDamageReport {
        asset_id: request.asset_id,
        booking_id: request.booking_id,
        reported_by: *user_id,
        damage_type: request.damage_type,
        severity: request.severity,
        description: request.description.clone(),
        estimated_cost: request.estimated_cost,
        photos: request.photos.clone(),
        discovery_timestamp: request.discovery_timestamp,
    };

    let report = damage_service.submit_damage_report(create).await?;
    Ok(HttpResponse::Ok().json(report))
}

/// Get damage report by ID
pub async fn get_damage_report(
    report_id: web::Path<Uuid>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    let report = damage_service.get_damage_report(*report_id).await?;
    Ok(HttpResponse::Ok().json(report))
}

/// Get damage reports for an asset
pub async fn get_asset_damage_reports(
    asset_id: web::Path<Uuid>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    let reports = damage_service.get_asset_damage_reports(*asset_id).await?;
    Ok(HttpResponse::Ok().json(reports))
}

/// Get damage reports by status
#[derive(Debug, Deserialize)]
pub struct GetReportsByStatusQuery {
    pub status: DamageStatus,
}

pub async fn get_reports_by_status(
    query: web::Query<GetReportsByStatusQuery>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    let reports = damage_service.get_reports_by_status(query.status).await?;
    Ok(HttpResponse::Ok().json(reports))
}

/// Update damage report request
#[derive(Debug, Deserialize)]
pub struct UpdateDamageReportRequest {
    pub damage_type: Option<DamageType>,
    pub severity: Option<DamageSeverity>,
    pub description: Option<String>,
    pub estimated_cost: Option<Decimal>,
    pub photos: Option<Vec<String>>,
    pub status: Option<DamageStatus>,
}

/// Update damage report
pub async fn update_damage_report(
    report_id: web::Path<Uuid>,
    request: web::Json<UpdateDamageReportRequest>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    let update = UpdateDamageReport {
        damage_type: request.damage_type,
        severity: request.severity,
        description: request.description.clone(),
        estimated_cost: request.estimated_cost,
        photos: request.photos.clone(),
        status: request.status,
    };

    let report = damage_service.update_damage_report(*report_id, update).await?;
    Ok(HttpResponse::Ok().json(report))
}

/// Start investigation request
#[derive(Debug, Deserialize)]
pub struct StartInvestigationRequest {
    pub investigator_id: Uuid,
    pub notes: Option<String>,
}

/// Start investigation for damage report
pub async fn start_investigation(
    report_id: web::Path<Uuid>,
    request: web::Json<StartInvestigationRequest>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    let investigation = damage_service.start_investigation(
        *report_id,
        request.investigator_id,
        request.notes.clone(),
    ).await?;

    Ok(HttpResponse::Ok().json(investigation))
}

/// Update investigation request
#[derive(Debug, Deserialize)]
pub struct UpdateInvestigationRequest {
    pub investigation_notes: Option<String>,
    pub evidence_collected: Option<Vec<serde_json::Value>>,
    pub liability_score: Option<i32>,
    pub recommended_liability: Option<LiabilityType>,
}

/// Update investigation
pub async fn update_investigation(
    investigation_id: web::Path<Uuid>,
    request: web::Json<UpdateInvestigationRequest>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    let update = UpdateInvestigation {
        investigation_notes: request.investigation_notes.clone(),
        evidence_collected: request.evidence_collected.clone(),
        liability_score: request.liability_score,
        recommended_liability: request.recommended_liability,
    };

    let investigation = damage_service.update_investigation(*investigation_id, update).await?;
    Ok(HttpResponse::Ok().json(investigation))
}

/// Complete investigation
pub async fn complete_investigation(
    investigation_id: web::Path<Uuid>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    let investigation = damage_service.complete_investigation(*investigation_id).await?;
    Ok(HttpResponse::Ok().json(investigation))
}

/// Allocate liability request
#[derive(Debug, Deserialize)]
pub struct AllocateLiabilityRequest {
    pub allocations: Vec<LiabilityAllocationItem>,
}

#[derive(Debug, Deserialize)]
pub struct LiabilityAllocationItem {
    pub user_id: Uuid,
    pub liability_percentage: Decimal,
    pub amount_owed: Decimal,
    pub payment_plan_months: Option<i32>,
    pub due_date: Option<NaiveDateTime>,
}

/// Allocate liability to users
pub async fn allocate_liability(
    report_id: web::Path<Uuid>,
    request: web::Json<AllocateLiabilityRequest>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    let allocations: Vec<CreateLiabilityAllocation> = request.allocations.iter()
        .map(|item| CreateLiabilityAllocation {
            damage_report_id: *report_id,
            user_id: item.user_id,
            liability_percentage: item.liability_percentage,
            amount_owed: item.amount_owed,
            payment_plan_months: item.payment_plan_months,
            due_date: item.due_date,
        })
        .collect();

    let created_allocations = damage_service.allocate_liability(*report_id, allocations).await?;
    Ok(HttpResponse::Ok().json(created_allocations))
}

/// Get liability allocations for damage report
pub async fn get_report_allocations(
    report_id: web::Path<Uuid>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    let allocations = damage_service.get_report_allocations(*report_id).await?;
    Ok(HttpResponse::Ok().json(allocations))
}

/// Get user's liability allocations
pub async fn get_user_allocations(
    user_id: web::ReqData<Uuid>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    let allocations = damage_service.get_user_allocations(*user_id).await?;
    Ok(HttpResponse::Ok().json(allocations))
}

/// Record payment request
#[derive(Debug, Deserialize)]
pub struct RecordPaymentRequest {
    pub amount: Decimal,
}

/// Record liability payment
pub async fn record_liability_payment(
    allocation_id: web::Path<Uuid>,
    request: web::Json<RecordPaymentRequest>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    let allocation = damage_service.record_liability_payment(
        *allocation_id,
        request.amount,
    ).await?;

    Ok(HttpResponse::Ok().json(allocation))
}

/// Create security deposit request
#[derive(Debug, Deserialize)]
pub struct CreateSecurityDepositRequest {
    pub booking_id: Uuid,
    pub asset_id: Uuid,
    pub deposit_amount: Decimal,
}

/// Create security deposit
pub async fn create_security_deposit(
    user_id: web::ReqData<Uuid>,
    request: web::Json<CreateSecurityDepositRequest>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    let create = CreateSecurityDeposit {
        booking_id: request.booking_id,
        user_id: *user_id,
        asset_id: request.asset_id,
        deposit_amount: request.deposit_amount,
    };

    let deposit = damage_service.create_security_deposit(create).await?;
    Ok(HttpResponse::Ok().json(deposit))
}

/// Get security deposit for booking
pub async fn get_booking_deposit(
    booking_id: web::Path<Uuid>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    let deposit = damage_service.get_booking_deposit(*booking_id).await?;
    Ok(HttpResponse::Ok().json(deposit))
}

/// Apply deposit to damage request
#[derive(Debug, Deserialize)]
pub struct ApplyDepositRequest {
    pub damage_report_id: Uuid,
}

/// Apply security deposit to damage costs
pub async fn apply_deposit_to_damage(
    deposit_id: web::Path<Uuid>,
    request: web::Json<ApplyDepositRequest>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    let deposit = damage_service.apply_deposit_to_damage(
        *deposit_id,
        request.damage_report_id,
    ).await?;

    Ok(HttpResponse::Ok().json(deposit))
}

/// Release deposit request
#[derive(Debug, Deserialize)]
pub struct ReleaseDepositRequest {
    pub transaction_hash: Option<String>,
}

/// Release security deposit
pub async fn release_deposit(
    deposit_id: web::Path<Uuid>,
    request: web::Json<ReleaseDepositRequest>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    let deposit = damage_service.release_deposit(
        *deposit_id,
        request.transaction_hash.clone(),
    ).await?;

    Ok(HttpResponse::Ok().json(deposit))
}

/// Get damage statistics for asset
pub async fn get_asset_damage_statistics(
    asset_id: web::Path<Uuid>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    let stats = damage_service.get_asset_damage_statistics(*asset_id).await?;
    Ok(HttpResponse::Ok().json(stats))
}

// ==================== Deposit Calculation Endpoints ====================

/// Calculate deposit amount for booking
/// Requirements: 23.1
pub async fn calculate_deposit_amount(
    booking_id: web::Path<Uuid>,
    deposit_calc_service: web::Data<DepositCalculationService>,
) -> Result<HttpResponse, AppError> {
    let calculation = deposit_calc_service
        .calculate_deposit_for_booking(*booking_id)
        .await?;
    Ok(HttpResponse::Ok().json(calculation))
}

// ==================== Deposit Payment Endpoints ====================

/// Initiate deposit payment request
#[derive(Debug, Deserialize)]
pub struct InitiateDepositPaymentRequest {
    pub chain: crate::models::payment::PaymentChain,
}

/// Initiate deposit payment
/// Requirements: 23.7
pub async fn initiate_deposit_payment(
    booking_id: web::Path<Uuid>,
    request: web::Json<InitiateDepositPaymentRequest>,
    deposit_payment_service: web::Data<DepositPaymentService>,
) -> Result<HttpResponse, AppError> {
    let chain = request.chain.clone();
    let instructions = deposit_payment_service
        .initiate_deposit_payment(*booking_id, chain)
        .await?;
    Ok(HttpResponse::Ok().json(instructions))
}

/// Check deposit payment status
/// Requirements: 23.7
pub async fn check_deposit_payment_status(
    booking_id: web::Path<Uuid>,
    chain: web::Query<crate::models::payment::PaymentChain>,
    deposit_payment_service: web::Data<DepositPaymentService>,
) -> Result<HttpResponse, AppError> {
    let status = deposit_payment_service
        .check_deposit_payment_status(*booking_id, chain.into_inner())
        .await?;
    Ok(HttpResponse::Ok().json(status))
}

/// Complete deposit payment request
#[derive(Debug, Deserialize)]
pub struct CompleteDepositPaymentRequest {
    pub asset_id: Uuid,
    pub amount_paid: Decimal,
    pub transaction_hash: String,
}

/// Complete deposit payment
/// Requirements: 23.7
pub async fn complete_deposit_payment(
    user_id: web::ReqData<Uuid>,
    booking_id: web::Path<Uuid>,
    request: web::Json<CompleteDepositPaymentRequest>,
    deposit_payment_service: web::Data<DepositPaymentService>,
) -> Result<HttpResponse, AppError> {
    let deposit = deposit_payment_service
        .complete_deposit_payment(
            *booking_id,
            *user_id,
            request.asset_id,
            request.amount_paid,
            request.transaction_hash.clone(),
        )
        .await?;
    Ok(HttpResponse::Ok().json(deposit))
}

/// Process deposit refund request
#[derive(Debug, Deserialize)]
pub struct ProcessDepositRefundRequest {
    pub refund_address: String,
}

/// Process deposit refund
/// Requirements: 23.3, 23.5
pub async fn process_deposit_refund(
    deposit_id: web::Path<Uuid>,
    request: web::Json<ProcessDepositRefundRequest>,
    deposit_payment_service: web::Data<DepositPaymentService>,
) -> Result<HttpResponse, AppError> {
    let refund = deposit_payment_service
        .process_deposit_refund(*deposit_id, request.refund_address.clone())
        .await?;
    Ok(HttpResponse::Ok().json(refund))
}

// ==================== Deposit Lifecycle Endpoints ====================

/// Auto-release eligible deposits
/// Requirements: 23.3
pub async fn auto_release_eligible_deposits(
    deposit_lifecycle_service: web::Data<DepositLifecycleService>,
) -> Result<HttpResponse, AppError> {
    let eligible_deposits = deposit_lifecycle_service
        .get_deposits_for_auto_release()
        .await?;
    
    let mut released_count = 0;
    for deposit in eligible_deposits {
        match deposit_lifecycle_service.auto_release_deposit(deposit.id, None).await {
            Ok(_) => released_count += 1,
            Err(e) => tracing::error!("Failed to auto-release deposit {}: {}", deposit.id, e),
        }
    }
    
    #[derive(Serialize)]
    struct AutoReleaseResponse {
        released_count: usize,
    }
    
    Ok(HttpResponse::Ok().json(AutoReleaseResponse { released_count }))
}

/// Manual release deposit request
#[derive(Debug, Deserialize)]
pub struct ManualReleaseDepositRequest {
    pub transaction_hash: Option<String>,
}

/// Manually release deposit (admin only)
/// Requirements: 23.3
pub async fn manual_release_deposit(
    admin_id: web::ReqData<Uuid>,
    deposit_id: web::Path<Uuid>,
    request: web::Json<ManualReleaseDepositRequest>,
    deposit_lifecycle_service: web::Data<DepositLifecycleService>,
) -> Result<HttpResponse, AppError> {
    let deposit = deposit_lifecycle_service
        .manual_release_deposit(*deposit_id, *admin_id, request.transaction_hash.clone())
        .await?;
    Ok(HttpResponse::Ok().json(deposit))
}

// ==================== Liability Scoring Endpoints ====================

/// Calculate liability score for damage report
/// Requirements: 22.1, 22.9
pub async fn calculate_liability_score(
    report_id: web::Path<Uuid>,
    liability_service: web::Data<LiabilityScoringService>,
) -> Result<HttpResponse, AppError> {
    let liability_score = liability_service.calculate_liability_score(*report_id).await?;
    Ok(HttpResponse::Ok().json(liability_score))
}

/// Get liability recommendations for damage report
/// Requirements: 22.9, 22.10
pub async fn get_liability_recommendations(
    report_id: web::Path<Uuid>,
    liability_service: web::Data<LiabilityScoringService>,
) -> Result<HttpResponse, AppError> {
    // First calculate the liability score
    let liability_score = liability_service.calculate_liability_score(*report_id).await?;
    
    // Then get allocation recommendations
    let recommendations = liability_service
        .recommend_liability_allocation(&liability_score)
        .await?;
    
    #[derive(Serialize)]
    struct LiabilityRecommendationResponse {
        liability_score: crate::services::liability_scoring::LiabilityScore,
        allocations: Vec<crate::services::liability_scoring::LiabilityAllocationRecommendation>,
    }
    
    let response = LiabilityRecommendationResponse {
        liability_score,
        allocations: recommendations,
    };
    
    Ok(HttpResponse::Ok().json(response))
}

/// Recalculate liability score for damage report
/// Requirements: 22.10
pub async fn recalculate_liability_score(
    report_id: web::Path<Uuid>,
    liability_service: web::Data<LiabilityScoringService>,
    damage_service: web::Data<DamageReportingService>,
) -> Result<HttpResponse, AppError> {
    // Calculate new liability score
    let liability_score = liability_service.calculate_liability_score(*report_id).await?;
    
    // Get the investigation for this report
    let investigation = damage_service.get_investigation_by_report(*report_id).await?;
    
    if let Some(inv) = investigation {
        // Update investigation with new score
        let update = UpdateInvestigation {
            investigation_notes: None,
            evidence_collected: None,
            liability_score: Some(liability_score.overall_score),
            recommended_liability: Some(liability_score.recommended_liability),
        };
        
        damage_service.update_investigation(inv.id, update).await?;
    }
    
    Ok(HttpResponse::Ok().json(liability_score))
}

/// Configure damage routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/damage")
            // Damage reports
            .route("/reports", web::post().to(submit_damage_report))
            .route("/reports/{report_id}", web::get().to(get_damage_report))
            .route("/reports/{report_id}", web::put().to(update_damage_report))
            .route("/reports/by-status", web::get().to(get_reports_by_status))
            .route("/assets/{asset_id}/reports", web::get().to(get_asset_damage_reports))
            .route("/assets/{asset_id}/statistics", web::get().to(get_asset_damage_statistics))
            
            // Investigations
            .route("/reports/{report_id}/investigation", web::post().to(start_investigation))
            .route("/investigations/{investigation_id}", web::put().to(update_investigation))
            .route("/investigations/{investigation_id}/complete", web::post().to(complete_investigation))
            
            // Liability scoring
            .route("/reports/{report_id}/calculate-liability", web::post().to(calculate_liability_score))
            .route("/reports/{report_id}/liability-recommendations", web::get().to(get_liability_recommendations))
            .route("/reports/{report_id}/recalculate-liability", web::post().to(recalculate_liability_score))
            
            // Liability allocations
            .route("/reports/{report_id}/allocations", web::post().to(allocate_liability))
            .route("/reports/{report_id}/allocations", web::get().to(get_report_allocations))
            .route("/allocations/my", web::get().to(get_user_allocations))
            .route("/allocations/{allocation_id}/payment", web::post().to(record_liability_payment))
            
            // Security deposits - Basic CRUD
            .route("/deposits", web::post().to(create_security_deposit))
            .route("/deposits/booking/{booking_id}", web::get().to(get_booking_deposit))
            .route("/deposits/{deposit_id}/apply", web::post().to(apply_deposit_to_damage))
            .route("/deposits/{deposit_id}/release", web::post().to(release_deposit))
            
            // Security deposits - Calculation
            .route("/deposits/calculate/{booking_id}", web::get().to(calculate_deposit_amount))
            
            // Security deposits - Payment
            .route("/deposits/payment/{booking_id}/initiate", web::post().to(initiate_deposit_payment))
            .route("/deposits/payment/{booking_id}/status", web::get().to(check_deposit_payment_status))
            .route("/deposits/payment/{booking_id}/complete", web::post().to(complete_deposit_payment))
            .route("/deposits/{deposit_id}/refund", web::post().to(process_deposit_refund))
            
            // Security deposits - Lifecycle
            .route("/deposits/auto-release", web::post().to(auto_release_eligible_deposits))
            .route("/deposits/{deposit_id}/manual-release", web::post().to(manual_release_deposit))
    );
}
