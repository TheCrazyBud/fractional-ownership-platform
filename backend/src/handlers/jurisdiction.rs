use crate::error::AppError;
use crate::middleware::auth::ClaimsExt;
use crate::services::compliance::ComplianceService;
use crate::services::jurisdiction::{DetermineJurisdictionResponse, EligibilityResult, Jurisdiction};
use actix_web::{web, HttpRequest, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Request to determine jurisdiction
#[derive(Debug, Serialize, Deserialize)]
pub struct DetermineJurisdictionRequest {
    pub ip_address: Option<String>,
}

/// Response for jurisdiction determination
#[derive(Debug, Serialize, Deserialize)]
pub struct JurisdictionResponse {
    pub user_id: String,
    pub jurisdiction: Jurisdiction,
    pub determined_at: String,
}

/// Request to check eligibility
#[derive(Debug, Serialize, Deserialize)]
pub struct CheckEligibilityRequest {
    pub action: String,
    pub parameters: serde_json::Value,
}

/// Response for eligibility check
#[derive(Debug, Serialize, Deserialize)]
pub struct CheckEligibilityResponse {
    pub user_id: String,
    pub action: String,
    pub eligible: bool,
    pub reasons: Vec<String>,
    pub required_actions: Vec<String>,
}

/// POST /api/jurisdiction/determine
/// 
/// Determine jurisdiction for the authenticated user based on IP address and KYC data.
/// 
/// Request body:
/// ```json
/// {
///   "ip_address": "192.168.1.1"  // Optional, will use request IP if not provided
/// }
/// ```
/// 
/// Response:
/// ```json
/// {
///   "user_id": "uuid",
///   "jurisdiction": {
///     "country": "US",
///     "state": "CA",
///     "rules": [...],
///     "determination_method": "IpAddress"
///   },
///   "determined_at": "timestamp"
/// }
/// ```
pub async fn determine_jurisdiction(
    req: HttpRequest,
    compliance_service: web::Data<ComplianceService>,
    request: web::Json<DetermineJurisdictionRequest>,
) -> Result<impl Responder, AppError> {
    // Get authenticated user from JWT claims
    let claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID in token".to_string()))?;

    // Get IP address from request if not provided
    let ip_address = request.ip_address.clone().or_else(|| {
        req.connection_info()
            .realip_remote_addr()
            .map(|s| s.to_string())
    });

    let response = compliance_service
        .determine_jurisdiction(user_id, ip_address)
        .await?;

    Ok(HttpResponse::Ok().json(JurisdictionResponse {
        user_id: response.user_id.to_string(),
        jurisdiction: response.jurisdiction,
        determined_at: response.determined_at,
    }))
}

/// GET /api/jurisdiction/:user_id
/// 
/// Get jurisdiction information for a user (authenticated, own jurisdiction only).
/// 
/// Response:
/// ```json
/// {
///   "country": "US",
///   "state": "CA",
///   "rules": [...],
///   "determination_method": "IpAddress"
/// }
/// ```
pub async fn get_jurisdiction(
    req: HttpRequest,
    compliance_service: web::Data<ComplianceService>,
    user_id: web::Path<Uuid>,
) -> Result<impl Responder, AppError> {
    // Get authenticated user from JWT claims
    let claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    let authenticated_user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID in token".to_string()))?;

    let target_user_id = user_id.into_inner();

    // Verify user can only view their own jurisdiction
    if authenticated_user_id != target_user_id {
        return Err(AppError::Forbidden(
            "You can only view your own jurisdiction".to_string(),
        ));
    }

    let jurisdiction = compliance_service
        .get_user_jurisdiction(target_user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Jurisdiction not determined for user".to_string()))?;

    Ok(HttpResponse::Ok().json(jurisdiction))
}

/// POST /api/jurisdiction/check-eligibility
/// 
/// Check if user is eligible for a specific action based on jurisdiction rules.
/// 
/// Request body:
/// ```json
/// {
///   "action": "purchase_asset",
///   "parameters": {
///     "investment_amount_usd": 50000,
///     "is_accredited_investor": false,
///     "asset_type": "REAL_ESTATE"
///   }
/// }
/// ```
/// 
/// Response:
/// ```json
/// {
///   "user_id": "uuid",
///   "action": "purchase_asset",
///   "eligible": false,
///   "reasons": ["Investment amount exceeds maximum..."],
///   "required_actions": ["Complete accredited investor verification"]
/// }
/// ```
pub async fn check_eligibility(
    req: HttpRequest,
    compliance_service: web::Data<ComplianceService>,
    request: web::Json<CheckEligibilityRequest>,
) -> Result<impl Responder, AppError> {
    // Get authenticated user from JWT claims
    let claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID in token".to_string()))?;

    let result = compliance_service
        .check_jurisdiction_eligibility(user_id, &request.action, &request.parameters)
        .await?;

    Ok(HttpResponse::Ok().json(CheckEligibilityResponse {
        user_id: user_id.to_string(),
        action: request.action.clone(),
        eligible: result.eligible,
        reasons: result.reasons,
        required_actions: result.required_actions,
    }))
}

/// Configure jurisdiction routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::middleware::auth::AuthMiddleware;

    cfg.service(
        web::scope("/api/jurisdiction")
            // All jurisdiction routes require authentication
            .service(
                web::resource("/determine")
                    .wrap(AuthMiddleware)
                    .route(web::post().to(determine_jurisdiction))
            )
            .service(
                web::resource("/{user_id}")
                    .wrap(AuthMiddleware)
                    .route(web::get().to(get_jurisdiction))
            )
            .service(
                web::resource("/check-eligibility")
                    .wrap(AuthMiddleware)
                    .route(web::post().to(check_eligibility))
            ),
    );
}
