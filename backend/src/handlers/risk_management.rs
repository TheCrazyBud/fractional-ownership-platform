use crate::error::AppError;
use crate::models::risk_profile::*;
use crate::services::anomaly_detection::AnomalyDetectionService;
use crate::services::risk_scoring::RiskScoringService;
use actix_web::{web, HttpResponse};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Get user's risk profile
pub async fn get_user_risk_profile(
    user_id: web::Path<Uuid>,
    risk_service: web::Data<RiskScoringService>,
) -> Result<HttpResponse, AppError> {
    let profile = risk_service.get_user_risk_profile(*user_id).await?;

    match profile {
        Some(p) => Ok(HttpResponse::Ok().json(p)),
        None => Err(AppError::NotFound("Risk profile not found".to_string())),
    }
}

/// Calculate/update user's risk score
pub async fn calculate_risk_score(
    user_id: web::Path<Uuid>,
    risk_service: web::Data<RiskScoringService>,
) -> Result<HttpResponse, AppError> {
    let profile = risk_service.calculate_risk_score(*user_id).await?;
    Ok(HttpResponse::Ok().json(profile))
}

/// Get high-risk users for admin review
#[derive(Debug, Deserialize)]
pub struct HighRiskQuery {
    #[serde(default = "default_limit")]
    limit: i64,
}

fn default_limit() -> i64 {
    50
}

pub async fn get_high_risk_users(
    query: web::Query<HighRiskQuery>,
    risk_service: web::Data<RiskScoringService>,
) -> Result<HttpResponse, AppError> {
    let users = risk_service.get_high_risk_users(query.limit).await?;
    Ok(HttpResponse::Ok().json(users))
}

/// Add fraud flag to user
#[derive(Debug, Deserialize)]
pub struct AddFraudFlagRequest {
    pub flag_type: String,
    pub details: serde_json::Value,
}

pub async fn add_fraud_flag(
    user_id: web::Path<Uuid>,
    request: web::Json<AddFraudFlagRequest>,
    risk_service: web::Data<RiskScoringService>,
) -> Result<HttpResponse, AppError> {
    let profile = risk_service.add_fraud_flag(
        *user_id,
        &request.flag_type,
        request.details.clone(),
    ).await?;

    Ok(HttpResponse::Ok().json(profile))
}

/// Get pending anomalies for review
#[derive(Debug, Deserialize)]
pub struct PendingAnomaliesQuery {
    #[serde(default = "default_anomaly_limit")]
    limit: i64,
}

fn default_anomaly_limit() -> i64 {
    100
}

pub async fn get_pending_anomalies(
    query: web::Query<PendingAnomaliesQuery>,
    anomaly_service: web::Data<AnomalyDetectionService>,
) -> Result<HttpResponse, AppError> {
    let anomalies = anomaly_service.get_pending_anomalies(query.limit).await?;
    Ok(HttpResponse::Ok().json(anomalies))
}

/// Review an anomaly
#[derive(Debug, Deserialize)]
pub struct ReviewAnomalyRequest {
    pub status: AnomalyStatus,
    pub action_taken: Option<String>,
}

pub async fn review_anomaly(
    anomaly_id: web::Path<Uuid>,
    request: web::Json<ReviewAnomalyRequest>,
    reviewer_id: web::ReqData<Uuid>, // From auth middleware
    anomaly_service: web::Data<AnomalyDetectionService>,
) -> Result<HttpResponse, AppError> {
    let anomaly = anomaly_service.review_anomaly(
        *anomaly_id,
        request.status.clone(),
        request.action_taken.clone(),
        *reviewer_id,
    ).await?;

    Ok(HttpResponse::Ok().json(anomaly))
}

/// Get user's anomaly history
#[derive(Debug, Deserialize)]
pub struct UserAnomaliesQuery {
    #[serde(default = "default_anomaly_limit")]
    limit: i64,
}

pub async fn get_user_anomalies(
    user_id: web::Path<Uuid>,
    query: web::Query<UserAnomaliesQuery>,
    anomaly_service: web::Data<AnomalyDetectionService>,
) -> Result<HttpResponse, AppError> {
    let anomalies = anomaly_service.get_user_anomalies(*user_id, query.limit).await?;
    Ok(HttpResponse::Ok().json(anomalies))
}

/// Get user's device fingerprints
pub async fn get_user_devices(
    user_id: web::Path<Uuid>,
    risk_service: web::Data<RiskScoringService>,
) -> Result<HttpResponse, AppError> {
    // This would need to be added to RiskScoringService
    // For now, return empty array
    Ok(HttpResponse::Ok().json(Vec::<DeviceFingerprint>::new()))
}

/// Risk management statistics
#[derive(Debug, Serialize)]
pub struct RiskStatistics {
    pub total_users: i64,
    pub low_risk_users: i64,
    pub medium_risk_users: i64,
    pub high_risk_users: i64,
    pub critical_risk_users: i64,
    pub pending_anomalies: i64,
    pub confirmed_fraud_count: i64,
}

pub async fn get_risk_statistics(
    risk_service: web::Data<RiskScoringService>,
    anomaly_service: web::Data<AnomalyDetectionService>,
) -> Result<HttpResponse, AppError> {
    // Get high-risk users count
    let high_risk = risk_service.get_high_risk_users(1000).await?;
    let critical_count = high_risk.iter()
        .filter(|u| u.risk_level == RiskLevel::Critical)
        .count() as i64;
    let high_count = high_risk.iter()
        .filter(|u| u.risk_level == RiskLevel::High)
        .count() as i64;

    // Get pending anomalies
    let pending = anomaly_service.get_pending_anomalies(1000).await?;

    let stats = RiskStatistics {
        total_users: 0, // Would need to query user count
        low_risk_users: 0,
        medium_risk_users: 0,
        high_risk_users: high_count,
        critical_risk_users: critical_count,
        pending_anomalies: pending.len() as i64,
        confirmed_fraud_count: 0,
    };

    Ok(HttpResponse::Ok().json(stats))
}

/// Configure risk management routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/admin/risk")
            .route("/users/{user_id}/profile", web::get().to(get_user_risk_profile))
            .route("/users/{user_id}/calculate", web::post().to(calculate_risk_score))
            .route("/users/{user_id}/fraud-flag", web::post().to(add_fraud_flag))
            .route("/users/{user_id}/anomalies", web::get().to(get_user_anomalies))
            .route("/users/{user_id}/devices", web::get().to(get_user_devices))
            .route("/users/high-risk", web::get().to(get_high_risk_users))
            .route("/anomalies/pending", web::get().to(get_pending_anomalies))
            .route("/anomalies/{anomaly_id}/review", web::post().to(review_anomaly))
            .route("/statistics", web::get().to(get_risk_statistics))
    );
}
