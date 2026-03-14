use crate::error::AppError;
use crate::middleware::auth::ClaimsExt;
use crate::services::compliance::{
    AmlScreeningRequest, ComplianceService, InitiateKycRequest, SumsubWebhookPayload,
};
use crate::services::sanctions::SanctionsScreeningRequest;
use actix_web::{web, HttpRequest, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Response for KYC initiation
#[derive(Debug, Serialize, Deserialize)]
pub struct InitiateKycResponse {
    pub applicant_id: String,
    pub access_token: String,
    pub sdk_url: String,
}

/// Response for KYC status
#[derive(Debug, Serialize, Deserialize)]
pub struct KycStatusResponse {
    pub user_id: String,
    pub kyc_status: String,
}

/// Response for AML screening
#[derive(Debug, Serialize, Deserialize)]
pub struct AmlScreeningResponse {
    pub user_id: String,
    pub wallet_address: String,
    pub risk_level: String,
    pub risk_reason: Option<String>,
    pub flags: Vec<String>,
    pub screened_at: String,
    pub is_blocked: bool,
}

/// Response for transaction eligibility check
#[derive(Debug, Serialize, Deserialize)]
pub struct EligibilityResponse {
    pub user_id: String,
    pub is_eligible: bool,
    pub has_kyc: bool,
    pub has_aml: bool,
}

/// Response for sanctions screening
#[derive(Debug, Serialize, Deserialize)]
pub struct SanctionsScreeningResponse {
    pub user_id: String,
    pub is_sanctioned: bool,
    pub match_type: Option<String>,
    pub match_details: Option<String>,
    pub screened_at: String,
}

/// Response for sanctions statistics
#[derive(Debug, Serialize, Deserialize)]
pub struct SanctionsStatisticsResponse {
    pub total_names: usize,
    pub total_addresses: usize,
    pub total_countries: usize,
    pub last_updated: Option<String>,
}

/// POST /api/compliance/kyc/initiate
/// 
/// Initiate KYC verification for the authenticated user.
/// Creates an applicant in Sumsub and returns SDK access token.
/// 
/// Request body:
/// ```json
/// {
///   "level_name": "basic-kyc-level"  // Optional, defaults to "basic-kyc-level"
/// }
/// ```
/// 
/// Response:
/// ```json
/// {
///   "applicant_id": "sumsub_applicant_id",
///   "access_token": "sdk_access_token",
///   "sdk_url": "https://api.sumsub.com/websdk"
/// }
/// ```
pub async fn initiate_kyc(
    req: HttpRequest,
    compliance_service: web::Data<ComplianceService>,
    request: web::Json<InitiateKycRequest>,
) -> Result<impl Responder, AppError> {
    // Get authenticated user from JWT claims
    let claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID in token".to_string()))?;

    // Verify the user is initiating KYC for themselves
    if request.user_id != user_id {
        return Err(AppError::Forbidden(
            "You can only initiate KYC for yourself".to_string(),
        ));
    }

    let response = compliance_service.initiate_kyc(request.into_inner()).await?;

    Ok(HttpResponse::Ok().json(InitiateKycResponse {
        applicant_id: response.applicant_id,
        access_token: response.access_token,
        sdk_url: response.sdk_url,
    }))
}

/// POST /api/compliance/kyc/webhook
/// 
/// Webhook endpoint for Sumsub to send KYC verification results.
/// This endpoint is called by Sumsub when verification status changes.
/// 
/// Request body: Sumsub webhook payload
/// 
/// Response: 200 OK
pub async fn kyc_webhook(
    compliance_service: web::Data<ComplianceService>,
    payload: web::Json<SumsubWebhookPayload>,
) -> Result<impl Responder, AppError> {
    compliance_service
        .handle_kyc_webhook(payload.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "status": "processed"
    })))
}

/// GET /api/compliance/kyc/status/:user_id
/// 
/// Get KYC status for a user (authenticated, own status only).
/// 
/// Response:
/// ```json
/// {
///   "user_id": "uuid",
///   "kyc_status": "PENDING|APPROVED|REJECTED"
/// }
/// ```
pub async fn get_kyc_status(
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

    // Verify user can only view their own KYC status
    if authenticated_user_id != target_user_id {
        return Err(AppError::Forbidden(
            "You can only view your own KYC status".to_string(),
        ));
    }

    let kyc_status = compliance_service.get_kyc_status(target_user_id).await?;

    Ok(HttpResponse::Ok().json(KycStatusResponse {
        user_id: target_user_id.to_string(),
        kyc_status,
    }))
}

/// GET /api/compliance/kyc/records/:user_id
/// 
/// Get KYC verification records for a user (authenticated, own records only).
/// 
/// Response: Array of compliance records
pub async fn get_kyc_records(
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

    // Verify user can only view their own KYC records
    if authenticated_user_id != target_user_id {
        return Err(AppError::Forbidden(
            "You can only view your own KYC records".to_string(),
        ));
    }

    let records = compliance_service.get_kyc_records(target_user_id).await?;

    Ok(HttpResponse::Ok().json(records))
}

/// POST /api/compliance/aml/screen
/// 
/// Perform AML screening on a wallet address for the authenticated user.
/// Screens the address with Chainalysis and stores the results.
/// 
/// Request body:
/// ```json
/// {
///   "user_id": "uuid",
///   "wallet_address": "wallet_address_string",
///   "chain": "solana|ethereum|bitcoin"
/// }
/// ```
/// 
/// Response:
/// ```json
/// {
///   "user_id": "uuid",
///   "wallet_address": "wallet_address_string",
///   "risk_level": "LOW|MEDIUM|HIGH|SEVERE",
///   "risk_reason": "optional reason",
///   "flags": ["flag1", "flag2"],
///   "screened_at": "timestamp",
///   "is_blocked": false
/// }
/// ```
pub async fn screen_aml(
    req: HttpRequest,
    compliance_service: web::Data<ComplianceService>,
    request: web::Json<AmlScreeningRequest>,
) -> Result<impl Responder, AppError> {
    // Get authenticated user from JWT claims
    let claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    let authenticated_user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID in token".to_string()))?;

    // Verify the user is screening their own wallet
    if request.user_id != authenticated_user_id {
        return Err(AppError::Forbidden(
            "You can only screen your own wallet addresses".to_string(),
        ));
    }

    let response = compliance_service.screen_aml(request.into_inner()).await?;

    Ok(HttpResponse::Ok().json(AmlScreeningResponse {
        user_id: response.user_id.to_string(),
        wallet_address: response.wallet_address,
        risk_level: response.risk_level,
        risk_reason: response.risk_reason,
        flags: response.flags,
        screened_at: response.screened_at,
        is_blocked: response.is_blocked,
    }))
}

/// GET /api/compliance/aml/records/:user_id
/// 
/// Get AML screening records for a user (authenticated, own records only).
/// 
/// Response: Array of compliance records
pub async fn get_aml_records(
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

    // Verify user can only view their own AML records
    if authenticated_user_id != target_user_id {
        return Err(AppError::Forbidden(
            "You can only view your own AML records".to_string(),
        ));
    }

    let records = compliance_service.get_aml_records(target_user_id).await?;

    Ok(HttpResponse::Ok().json(records))
}

/// GET /api/compliance/eligibility/:user_id
/// 
/// Check if user is eligible for transactions (KYC approved and AML passed).
/// 
/// Response:
/// ```json
/// {
///   "user_id": "uuid",
///   "is_eligible": true,
///   "has_kyc": true,
///   "has_aml": true
/// }
/// ```
pub async fn check_eligibility(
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

    // Verify user can only check their own eligibility
    if authenticated_user_id != target_user_id {
        return Err(AppError::Forbidden(
            "You can only check your own eligibility".to_string(),
        ));
    }

    let is_eligible = compliance_service
        .is_eligible_for_transactions(target_user_id)
        .await?;
    
    let has_kyc = compliance_service.has_approved_kyc(target_user_id).await?;
    let has_aml = compliance_service.has_passed_aml(target_user_id).await?;

    Ok(HttpResponse::Ok().json(EligibilityResponse {
        user_id: target_user_id.to_string(),
        is_eligible,
        has_kyc,
        has_aml,
    }))
}

/// POST /api/compliance/sanctions/screen
/// 
/// Screen user for sanctions (admin only or self-screening).
/// Checks name, country, wallet address, and IP address against OFAC sanctions list.
/// 
/// Request body:
/// ```json
/// {
///   "user_id": "uuid",
///   "full_name": "John Doe",  // Optional
///   "country": "US",  // Optional, ISO 2-letter code
///   "wallet_address": "wallet_address",  // Optional
///   "ip_address": "192.168.1.1"  // Optional
/// }
/// ```
/// 
/// Response:
/// ```json
/// {
///   "user_id": "uuid",
///   "is_sanctioned": false,
///   "match_type": null,
///   "match_details": null,
///   "screened_at": "timestamp"
/// }
/// ```
pub async fn screen_sanctions(
    req: HttpRequest,
    compliance_service: web::Data<ComplianceService>,
    request: web::Json<SanctionsScreeningRequest>,
) -> Result<impl Responder, AppError> {
    // Get authenticated user from JWT claims
    let claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    let authenticated_user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID in token".to_string()))?;

    // Verify the user is screening themselves (or is admin - TODO: add admin role check)
    if request.user_id != authenticated_user_id {
        return Err(AppError::Forbidden(
            "You can only screen yourself for sanctions".to_string(),
        ));
    }

    let response = compliance_service
        .screen_sanctions_registration(request.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(SanctionsScreeningResponse {
        user_id: response.user_id.to_string(),
        is_sanctioned: response.is_sanctioned,
        match_type: response.match_type,
        match_details: response.match_details,
        screened_at: response.screened_at,
    }))
}

/// GET /api/compliance/sanctions/status/:user_id
/// 
/// Get sanctions screening status for a user (authenticated, own status only).
/// Returns the latest sanctions screening result.
/// 
/// Response:
/// ```json
/// {
///   "user_id": "uuid",
///   "is_sanctioned": false,
///   "match_type": null,
///   "match_details": null,
///   "screened_at": "timestamp"
/// }
/// ```
pub async fn get_sanctions_status(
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

    // Verify user can only view their own sanctions status
    if authenticated_user_id != target_user_id {
        return Err(AppError::Forbidden(
            "You can only view your own sanctions status".to_string(),
        ));
    }

    // Get latest sanctions check record
    use crate::models::compliance::ComplianceRecordType;
    let compliance_repo = compliance_service.get_compliance_repo();
    let latest_sanctions = compliance_repo
        .get_latest_by_user_and_type(target_user_id, ComplianceRecordType::SanctionsCheck)
        .await?;

    if let Some(sanctions_record) = latest_sanctions {
        let data = sanctions_record.data;
        let is_sanctioned = data.get("is_sanctioned").and_then(|v| v.as_bool()).unwrap_or(false);
        let match_type = data.get("match_type").and_then(|v| v.as_str()).map(|s| s.to_string());
        let match_details = data.get("match_details").and_then(|v| v.as_str()).map(|s| s.to_string());
        let screened_at = data.get("screened_at").and_then(|v| v.as_str()).unwrap_or("").to_string();

        Ok(HttpResponse::Ok().json(SanctionsScreeningResponse {
            user_id: target_user_id.to_string(),
            is_sanctioned,
            match_type,
            match_details,
            screened_at,
        }))
    } else {
        Err(AppError::NotFound("No sanctions screening found for user".to_string()))
    }
}

/// GET /api/compliance/sanctions/statistics
/// 
/// Get sanctions screening statistics (admin only).
/// Returns information about the sanctions database.
/// 
/// Response:
/// ```json
/// {
///   "total_names": 1000,
///   "total_addresses": 50,
///   "total_countries": 5,
///   "last_updated": "timestamp"
/// }
/// ```
pub async fn get_sanctions_statistics(
    req: HttpRequest,
    compliance_service: web::Data<ComplianceService>,
) -> Result<impl Responder, AppError> {
    // Get authenticated user from JWT claims
    let _claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    // TODO: Add admin role check here

    let stats = compliance_service.get_sanctions_statistics().await?;

    Ok(HttpResponse::Ok().json(SanctionsStatisticsResponse {
        total_names: stats.total_names,
        total_addresses: stats.total_addresses,
        total_countries: stats.total_countries,
        last_updated: stats.last_updated.map(|dt| dt.to_rfc3339()),
    }))
}

/// Configure compliance routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::middleware::auth::AuthMiddleware;

    cfg.service(
        web::scope("/api/compliance")
            // Public webhook endpoint (no auth required)
            .route("/kyc/webhook", web::post().to(kyc_webhook))
            // Protected KYC routes (require authentication)
            .service(
                web::resource("/kyc/initiate")
                    .wrap(AuthMiddleware)
                    .route(web::post().to(initiate_kyc))
            )
            .service(
                web::resource("/kyc/status/{user_id}")
                    .wrap(AuthMiddleware)
                    .route(web::get().to(get_kyc_status))
            )
            .service(
                web::resource("/kyc/records/{user_id}")
                    .wrap(AuthMiddleware)
                    .route(web::get().to(get_kyc_records))
            )
            // Protected AML routes (require authentication)
            .service(
                web::resource("/aml/screen")
                    .wrap(AuthMiddleware)
                    .route(web::post().to(screen_aml))
            )
            .service(
                web::resource("/aml/records/{user_id}")
                    .wrap(AuthMiddleware)
                    .route(web::get().to(get_aml_records))
            )
            // Protected eligibility check (require authentication)
            .service(
                web::resource("/eligibility/{user_id}")
                    .wrap(AuthMiddleware)
                    .route(web::get().to(check_eligibility))
            )
            // Protected sanctions routes (require authentication)
            .service(
                web::resource("/sanctions/screen")
                    .wrap(AuthMiddleware)
                    .route(web::post().to(screen_sanctions))
            )
            .service(
                web::resource("/sanctions/status/{user_id}")
                    .wrap(AuthMiddleware)
                    .route(web::get().to(get_sanctions_status))
            )
            .service(
                web::resource("/sanctions/statistics")
                    .wrap(AuthMiddleware)
                    .route(web::get().to(get_sanctions_statistics))
            ),
    );
}
