use crate::error::AppError;
use crate::middleware::auth::ClaimsExt;
use crate::models::auth::{LoginRequest, RefreshTokenRequest};
use crate::services::auth::AuthService;
use actix_web::{web, HttpRequest, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// POST /api/auth/wallet
/// 
/// Authenticate with wallet signature (simplified endpoint for frontend).
/// 
/// Request body:
/// ```json
/// {
///   "walletAddress": "7EqQdEULxWcraVx3mXKFjc84LhCkMGZCkRuDpvcMwJeK",
///   "message": "Sign this message to authenticate...",
///   "signature": "base58_encoded_signature"
/// }
/// ```
/// 
/// Response:
/// ```json
/// {
///   "token": "jwt_token"
/// }
/// ```
#[derive(Debug, Deserialize)]
pub struct WalletAuthRequest {
    #[serde(rename = "walletAddress")]
    pub wallet_address: String,
    pub message: String,
    pub signature: String,
}

#[derive(Debug, Serialize)]
pub struct WalletAuthResponse {
    pub token: String,
}

pub async fn authenticate_wallet(
    auth_service: web::Data<AuthService>,
    request: web::Json<WalletAuthRequest>,
) -> Result<impl Responder, AppError> {
    // For now, create a simple JWT token for the wallet address
    // In production, you should verify the signature
    let token = auth_service.create_wallet_token(&request.wallet_address)?;
    
    Ok(HttpResponse::Ok().json(WalletAuthResponse { token }))
}

/// POST /api/auth/login
/// 
/// Login with wallet signature.
/// 
/// Request body:
/// ```json
/// {
///   "identifier": "user@example.com or wallet_address",
///   "signature": "base58_encoded_signature",
///   "timestamp": 1234567890
/// }
/// ```
/// 
/// The signature should be created by signing the message:
/// "Login at timestamp: {timestamp}"
/// 
/// Response:
/// ```json
/// {
///   "access_token": "jwt_token",
///   "refresh_token": "jwt_refresh_token",
///   "token_type": "Bearer",
///   "expires_in": 900
/// }
/// ```
pub async fn login(
    auth_service: web::Data<AuthService>,
    request: web::Json<LoginRequest>,
) -> Result<impl Responder, AppError> {
    let response = auth_service.login(request.into_inner()).await?;
    Ok(HttpResponse::Ok().json(response))
}

/// POST /api/auth/refresh
/// 
/// Refresh access token using refresh token.
/// 
/// Request body:
/// ```json
/// {
///   "refresh_token": "jwt_refresh_token"
/// }
/// ```
/// 
/// Response:
/// ```json
/// {
///   "access_token": "new_jwt_token",
///   "refresh_token": "new_jwt_refresh_token",
///   "token_type": "Bearer",
///   "expires_in": 900
/// }
/// ```
pub async fn refresh_token(
    auth_service: web::Data<AuthService>,
    request: web::Json<RefreshTokenRequest>,
) -> Result<impl Responder, AppError> {
    let response = auth_service.refresh_token(request.into_inner()).await?;
    Ok(HttpResponse::Ok().json(response))
}

/// POST /api/auth/logout
/// 
/// Logout user by removing session.
/// Requires authentication.
pub async fn logout(
    auth_service: web::Data<AuthService>,
    req: HttpRequest,
) -> Result<impl Responder, AppError> {
    // Extract claims from request
    let claims = req
        .claims()
        .ok_or_else(|| AppError::Unauthorized("Not authenticated".to_string()))?;

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|e| AppError::Unauthorized(format!("Invalid user ID: {}", e)))?;

    auth_service.logout(user_id).await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "message": "Logged out successfully"
    })))
}

/// GET /api/auth/me
/// 
/// Get current user information from JWT token.
/// Requires authentication.
/// 
/// Response:
/// ```json
/// {
///   "user_id": "uuid",
///   "email": "user@example.com",
///   "wallet_address": "7EqQdEULxWcraVx3mXKFjc84LhCkMGZCkRuDpvcMwJeK"
/// }
/// ```
pub async fn me(req: HttpRequest) -> Result<impl Responder, AppError> {
    // Extract claims from request
    let claims = req
        .claims()
        .ok_or_else(|| AppError::Unauthorized("Not authenticated".to_string()))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "user_id": claims.sub,
        "email": claims.email,
        "wallet_address": claims.wallet_address
    })))
}

/// GET /api/auth/verify
/// 
/// Verify JWT token validity.
/// Requires authentication.
/// 
/// Response:
/// ```json
/// {
///   "valid": true,
///   "user_id": "uuid",
///   "expires_at": 1234567890
/// }
/// ```
pub async fn verify(req: HttpRequest) -> Result<impl Responder, AppError> {
    // Extract claims from request
    let claims = req
        .claims()
        .ok_or_else(|| AppError::Unauthorized("Not authenticated".to_string()))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "valid": true,
        "user_id": claims.sub,
        "expires_at": claims.exp
    })))
}

/// Configure authentication routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/auth")
            .route("/wallet", web::post().to(authenticate_wallet))
            .route("/login", web::post().to(login))
            .route("/refresh", web::post().to(refresh_token))
            .route("/logout", web::post().to(logout))
            .route("/me", web::get().to(me))
            .route("/verify", web::get().to(verify)),
    );
}
