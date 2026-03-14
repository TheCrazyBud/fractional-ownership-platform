use crate::error::AppError;
use crate::middleware::auth::ClaimsExt;
use crate::models::user::{AddWalletRequest, CreateUserRequest, UpdateUserRequest, User, WalletAddress};
use crate::services::user::UserService;
use actix_web::{web, HttpRequest, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Response for user registration
#[derive(Debug, Serialize, Deserialize)]
pub struct UserResponse {
    pub id: String,
    pub email: String,
    pub kyc_status: String,
    pub created_at: String,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id.to_string(),
            email: user.email,
            kyc_status: user.kyc_status.to_string(),
            created_at: user.created_at.to_rfc3339(),
        }
    }
}

/// Response for user profile (includes wallet addresses)
#[derive(Debug, Serialize, Deserialize)]
pub struct UserProfileResponse {
    pub id: String,
    pub email: String,
    pub kyc_status: String,
    pub jurisdiction_country: Option<String>,
    pub jurisdiction_state: Option<String>,
    pub wallet_addresses: Vec<WalletAddressResponse>,
    pub created_at: String,
    pub last_login_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WalletAddressResponse {
    pub id: String,
    pub address: String,
    pub chain: String,
    pub verified: bool,
    pub added_at: String,
}

impl From<WalletAddress> for WalletAddressResponse {
    fn from(wallet: WalletAddress) -> Self {
        Self {
            id: wallet.id.to_string(),
            address: wallet.address,
            chain: wallet.chain,
            verified: wallet.verified,
            added_at: wallet.added_at.to_rfc3339(),
        }
    }
}

/// POST /api/users/register
/// 
/// Register a new user with email and Solana wallet address.
/// Requires a valid signature from the wallet to prove ownership.
/// 
/// Request body:
/// ```json
/// {
///   "email": "user@example.com",
///   "wallet_address": "7EqQdEULxWcraVx3mXKFjc84LhCkMGZCkRuDpvcMwJeK",
///   "wallet_signature": "base58_encoded_signature"
/// }
/// ```
/// 
/// The signature should be created by signing the message:
/// "Register with email: {email}"
pub async fn register(
    user_service: web::Data<UserService>,
    request: web::Json<CreateUserRequest>,
) -> Result<impl Responder, AppError> {
    let user = user_service.register_user(request.into_inner()).await?;
    
    let response = UserResponse::from(user);
    
    Ok(HttpResponse::Created().json(response))
}

/// GET /api/users/:id
/// 
/// Get user profile by ID (public information)
/// Returns basic user info and wallet addresses
pub async fn get_user(
    user_service: web::Data<UserService>,
    user_id: web::Path<Uuid>,
) -> Result<impl Responder, AppError> {
    let user = user_service.get_user(user_id.into_inner()).await?;
    let wallets = user_service.get_wallet_addresses(user.id).await?;
    
    let response = UserProfileResponse {
        id: user.id.to_string(),
        email: user.email,
        kyc_status: user.kyc_status,
        jurisdiction_country: user.jurisdiction_country,
        jurisdiction_state: user.jurisdiction_state,
        wallet_addresses: wallets.into_iter().map(WalletAddressResponse::from).collect(),
        created_at: user.created_at.to_rfc3339(),
        last_login_at: user.last_login_at.map(|dt| dt.to_rfc3339()),
    };
    
    Ok(HttpResponse::Ok().json(response))
}

/// PATCH /api/users/:id
/// 
/// Update user profile (authenticated, own profile only)
/// Allows updating jurisdiction information
/// 
/// Request body:
/// ```json
/// {
///   "jurisdiction_country": "US",
///   "jurisdiction_state": "CA"
/// }
/// ```
pub async fn update_user(
    req: HttpRequest,
    user_service: web::Data<UserService>,
    user_id: web::Path<Uuid>,
    update_request: web::Json<UpdateUserRequest>,
) -> Result<impl Responder, AppError> {
    // Get authenticated user from JWT claims
    let claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    let authenticated_user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID in token".to_string()))?;

    let target_user_id = user_id.into_inner();

    // Verify user can only update their own profile
    if authenticated_user_id != target_user_id {
        return Err(AppError::Forbidden(
            "You can only update your own profile".to_string(),
        ));
    }

    let user = user_service
        .update_profile(
            target_user_id,
            update_request.jurisdiction_country.clone(),
            update_request.jurisdiction_state.clone(),
        )
        .await?;

    let wallets = user_service.get_wallet_addresses(user.id).await?;

    let response = UserProfileResponse {
        id: user.id.to_string(),
        email: user.email,
        kyc_status: user.kyc_status,
        jurisdiction_country: user.jurisdiction_country,
        jurisdiction_state: user.jurisdiction_state,
        wallet_addresses: wallets.into_iter().map(WalletAddressResponse::from).collect(),
        created_at: user.created_at.to_rfc3339(),
        last_login_at: user.last_login_at.map(|dt| dt.to_rfc3339()),
    };

    Ok(HttpResponse::Ok().json(response))
}

/// POST /api/users/:id/wallets
/// 
/// Add a new wallet address to user account (authenticated)
/// 
/// Request body:
/// ```json
/// {
///   "address": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb",
///   "chain": "ETHEREUM",
///   "signature": "signature_proving_ownership"
/// }
/// ```
pub async fn add_wallet(
    req: HttpRequest,
    user_service: web::Data<UserService>,
    user_id: web::Path<Uuid>,
    wallet_request: web::Json<AddWalletRequest>,
) -> Result<impl Responder, AppError> {
    // Get authenticated user from JWT claims
    let claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    let authenticated_user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID in token".to_string()))?;

    let target_user_id = user_id.into_inner();

    // Verify user can only add wallets to their own account
    if authenticated_user_id != target_user_id {
        return Err(AppError::Forbidden(
            "You can only add wallets to your own account".to_string(),
        ));
    }

    let wallet = user_service
        .add_wallet_address(
            target_user_id,
            &wallet_request.address,
            &wallet_request.chain,
            &wallet_request.signature,
        )
        .await?;

    let response = WalletAddressResponse::from(wallet);

    Ok(HttpResponse::Created().json(response))
}

/// DELETE /api/users/:id/wallets/:wallet_id
/// 
/// Remove a wallet address from user account (authenticated)
pub async fn remove_wallet(
    req: HttpRequest,
    user_service: web::Data<UserService>,
    path: web::Path<(Uuid, Uuid)>,
) -> Result<impl Responder, AppError> {
    let (user_id, wallet_id) = path.into_inner();

    // Get authenticated user from JWT claims
    let claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    let authenticated_user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID in token".to_string()))?;

    // Verify user can only remove wallets from their own account
    if authenticated_user_id != user_id {
        return Err(AppError::Forbidden(
            "You can only remove wallets from your own account".to_string(),
        ));
    }

    user_service.remove_wallet_address(user_id, wallet_id).await?;

    Ok(HttpResponse::NoContent().finish())
}

/// GET /api/users/:id/portfolio
/// 
/// Get user's asset ownership portfolio (authenticated)
/// Returns all assets owned by the user with ownership details
pub async fn get_portfolio(
    req: HttpRequest,
    user_service: web::Data<UserService>,
    user_id: web::Path<Uuid>,
) -> Result<impl Responder, AppError> {
    // Get authenticated user from JWT claims
    let claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    let authenticated_user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID in token".to_string()))?;

    let target_user_id = user_id.into_inner();

    // Verify user can only view their own portfolio
    if authenticated_user_id != target_user_id {
        return Err(AppError::Forbidden(
            "You can only view your own portfolio".to_string(),
        ));
    }

    let portfolio = user_service.get_portfolio(target_user_id).await?;

    Ok(HttpResponse::Ok().json(portfolio))
}

/// GET /api/users/:id/transactions/export
/// 
/// Export all user transactions as CSV (authenticated)
/// Includes payments, market trades, and revenue distributions
/// 
/// Requirements: 16.7 - CSV export of all transactions for external analysis
/// Property 72: CSV Export Validity - Exported file SHALL be valid CSV format
pub async fn export_transactions_csv(
    req: HttpRequest,
    user_service: web::Data<UserService>,
    user_id: web::Path<Uuid>,
) -> Result<impl Responder, AppError> {
    // Get authenticated user from JWT claims
    let claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required".to_string())
    })?;

    let authenticated_user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID in token".to_string()))?;

    let target_user_id = user_id.into_inner();

    // Verify user can only export their own transactions
    if authenticated_user_id != target_user_id {
        return Err(AppError::Forbidden(
            "You can only export your own transactions".to_string(),
        ));
    }

    let csv_data = user_service.export_transactions_csv(target_user_id).await?;

    Ok(HttpResponse::Ok()
        .content_type("text/csv")
        .insert_header((
            "Content-Disposition",
            format!("attachment; filename=\"transactions_{}.csv\"", target_user_id),
        ))
        .body(csv_data))
}

/// Configure user routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::middleware::auth::AuthMiddleware;

    cfg.service(
        web::scope("/api/users")
            // Public routes
            .route("/register", web::post().to(register))
            .route("/{id}", web::get().to(get_user))
            // Protected routes (require authentication)
            .service(
                web::resource("/{id}")
                    .wrap(AuthMiddleware)
                    .route(web::patch().to(update_user))
            )
            .service(
                web::resource("/{id}/wallets")
                    .wrap(AuthMiddleware)
                    .route(web::post().to(add_wallet))
            )
            .service(
                web::resource("/{id}/wallets/{wallet_id}")
                    .wrap(AuthMiddleware)
                    .route(web::delete().to(remove_wallet))
            )
            .service(
                web::resource("/{id}/portfolio")
                    .wrap(AuthMiddleware)
                    .route(web::get().to(get_portfolio))
            )
            .service(
                web::resource("/{id}/transactions/export")
                    .wrap(AuthMiddleware)
                    .route(web::get().to(export_transactions_csv))
            ),
    );
}
