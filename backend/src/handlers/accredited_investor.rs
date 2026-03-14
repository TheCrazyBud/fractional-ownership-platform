use crate::error::AppError;
use crate::middleware::auth::ClaimsExt;
use crate::models::accredited_investor::*;
use crate::services::accredited_investor::AccreditedInvestorService;
use actix_web::{web, HttpRequest, HttpResponse};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// POST /api/accredited-investor/verify
/// Initiate accredited investor verification
pub async fn initiate_verification(
    req: HttpRequest,
    service: web::Data<AccreditedInvestorService>,
    request: web::Json<InitiateAccreditedVerificationRequest>,
) -> Result<HttpResponse, AppError> {
    // Get authenticated user from JWT claims
    let claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID in token".to_string()))?;

    // Ensure user is verifying themselves
    if request.user_id != user_id {
        return Err(AppError::Forbidden(
            "Cannot initiate verification for another user".to_string(),
        ));
    }

    let response = service.initiate_verification(request.into_inner()).await?;

    Ok(HttpResponse::Created().json(response))
}

/// GET /api/accredited-investor/status
/// Get current accredited investor status
pub async fn get_verification_status(
    req: HttpRequest,
    service: web::Data<AccreditedInvestorService>,
) -> Result<HttpResponse, AppError> {
    // Get authenticated user from JWT claims
    let claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID in token".to_string()))?;

    let status = service
        .get_user_verification_status(user_id)
        .await?;

    match status {
        Some(status) => Ok(HttpResponse::Ok().json(status)),
        None => Ok(HttpResponse::Ok().json(serde_json::json!({
            "is_accredited": false,
            "status": "NOT_VERIFIED"
        }))),
    }
}

/// GET /api/accredited-investor/verifications
/// Get all verifications for current user
pub async fn get_user_verifications(
    req: HttpRequest,
    service: web::Data<AccreditedInvestorService>,
) -> Result<HttpResponse, AppError> {
    // Get authenticated user from JWT claims
    let claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID in token".to_string()))?;

    let verifications = service.get_user_verifications(user_id).await?;

    Ok(HttpResponse::Ok().json(verifications))
}

/// GET /api/accredited-investor/check/{user_id}
/// Check if a user is accredited (public endpoint for asset purchase validation)
pub async fn check_user_accredited(
    user_id: web::Path<Uuid>,
    service: web::Data<AccreditedInvestorService>,
) -> Result<HttpResponse, AppError> {
    let is_accredited = service.is_user_accredited(*user_id).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "user_id": *user_id,
        "is_accredited": is_accredited
    })))
}

/// Admin endpoints

#[derive(Debug, Deserialize)]
pub struct ApproveVerificationRequest {
    pub expires_in_days: Option<i64>,
}

/// POST /api/admin/accredited-investor/{verification_id}/approve
/// Approve accredited investor verification (admin only)
pub async fn approve_verification(
    req: HttpRequest,
    verification_id: web::Path<Uuid>,
    service: web::Data<AccreditedInvestorService>,
    request: web::Json<ApproveVerificationRequest>,
) -> Result<HttpResponse, AppError> {
    // Get authenticated user from JWT claims
    let _claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    // TODO: Add role-based access control check for admin
    // For now, any authenticated user can approve (should be restricted to admins)

    let response = service
        .approve_verification(*verification_id, request.expires_in_days)
        .await?;

    Ok(HttpResponse::Ok().json(response))
}

#[derive(Debug, Deserialize)]
pub struct RejectVerificationRequest {
    pub reason: String,
}

/// POST /api/admin/accredited-investor/{verification_id}/reject
/// Reject accredited investor verification (admin only)
pub async fn reject_verification(
    req: HttpRequest,
    verification_id: web::Path<Uuid>,
    service: web::Data<AccreditedInvestorService>,
    request: web::Json<RejectVerificationRequest>,
) -> Result<HttpResponse, AppError> {
    // Get authenticated user from JWT claims
    let _claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    // TODO: Add role-based access control check for admin
    // For now, any authenticated user can reject (should be restricted to admins)

    let response = service
        .reject_verification(*verification_id, request.reason.clone())
        .await?;

    Ok(HttpResponse::Ok().json(response))
}

/// GET /api/admin/accredited-investor/pending
/// Get all pending verifications (admin only)
pub async fn get_pending_verifications(
    req: HttpRequest,
    service: web::Data<AccreditedInvestorService>,
) -> Result<HttpResponse, AppError> {
    // Get authenticated user from JWT claims
    let _claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    // TODO: Add role-based access control check for admin
    // For now, any authenticated user can view pending (should be restricted to admins)

    let verifications = service.get_pending_verifications().await?;

    Ok(HttpResponse::Ok().json(verifications))
}

/// Configure routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/accredited-investor")
            .route("/verify", web::post().to(initiate_verification))
            .route("/status", web::get().to(get_verification_status))
            .route("/verifications", web::get().to(get_user_verifications))
            .route("/check/{user_id}", web::get().to(check_user_accredited)),
    )
    .service(
        web::scope("/api/admin/accredited-investor")
            .route("/{verification_id}/approve", web::post().to(approve_verification))
            .route("/{verification_id}/reject", web::post().to(reject_verification))
            .route("/pending", web::get().to(get_pending_verifications)),
    );
}
