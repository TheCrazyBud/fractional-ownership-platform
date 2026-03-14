use crate::error::AppError;
use crate::middleware::auth::ClaimsExt;
use crate::models::payment::PaymentChain;
use crate::services::investment_limits::InvestmentLimitsService;
use crate::services::payment::PaymentService;
use actix_web::{web, HttpRequest, HttpResponse, Responder};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use uuid::Uuid;

/// Request to initiate a payment for asset purchase
#[derive(Debug, Deserialize)]
pub struct InitiatePaymentRequest {
    pub asset_id: String,
    pub fraction_count: i32,
    pub payment_chain: String, // "SOLANA", "ETHEREUM", or "BITCOIN"
}

/// Response for payment initiation with investment limit information
#[derive(Debug, Serialize)]
pub struct InitiatePaymentResponse {
    pub payment_id: String,
    pub address: String,
    pub chain: String,
    pub amount_required: String,
    pub usd_value: String,
    pub expires_at: String,
    pub price_snapshot: PriceSnapshotResponse,
    pub investment_limit_info: InvestmentLimitInfo,
}

#[derive(Debug, Serialize)]
pub struct PriceSnapshotResponse {
    pub btc_usd: String,
    pub eth_usd: String,
    pub sol_usd: String,
    pub timestamp: String,
}

#[derive(Debug, Serialize)]
pub struct InvestmentLimitInfo {
    pub eligible: bool,
    pub current_limit: String,
    pub invested_amount: String,
    pub remaining_capacity: String,
    pub reason: Option<String>,
}

/// POST /api/payments/initiate
/// 
/// Initiate a payment for asset purchase with investment limits checking
/// 
/// This endpoint performs the following steps:
/// 1. Verify user is authenticated
/// 2. Check investment eligibility (limits enforcement)
/// 3. Calculate payment amounts
/// 4. Generate payment address
/// 5. Lock fractions to prevent double-spending
/// 
/// Requirements:
/// - Requirement 3.5: Pre-purchase eligibility check
/// - Requirement 3.6: Show remaining investment capacity
/// 
/// Request body:
/// ```json
/// {
///   "asset_id": "uuid",
///   "fraction_count": 10,
///   "payment_chain": "SOLANA"
/// }
/// ```
/// 
/// Response:
/// - 200 OK: Payment initiated successfully with payment address and limit info
/// - 400 Bad Request: Validation error or investment limit exceeded
/// - 401 Unauthorized: Authentication required
/// - 404 Not Found: Asset does not exist
pub async fn initiate_payment(
    req: HttpRequest,
    payment_service: web::Data<PaymentService>,
    limits_service: web::Data<InvestmentLimitsService>,
    request: web::Json<InitiatePaymentRequest>,
) -> Result<impl Responder, AppError> {
    // Verify user is authenticated
    let claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required to initiate payment".to_string())
    })?;

    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| {
        AppError::InternalError("Invalid user ID in token".to_string())
    })?;

    // Parse asset ID
    let asset_id = Uuid::parse_str(&request.asset_id).map_err(|_| {
        AppError::ValidationError(format!("Invalid asset ID: {}", request.asset_id))
    })?;

    // Parse payment chain
    let payment_chain = match request.payment_chain.to_uppercase().as_str() {
        "SOLANA" => PaymentChain::Solana,
        "ETHEREUM" => PaymentChain::Ethereum,
        "BITCOIN" => PaymentChain::Bitcoin,
        _ => {
            return Err(AppError::ValidationError(format!(
                "Invalid payment chain: {}. Must be SOLANA, ETHEREUM, or BITCOIN",
                request.payment_chain
            )));
        }
    };

    // Validate fraction count
    if request.fraction_count <= 0 {
        return Err(AppError::ValidationError(
            "Fraction count must be positive".to_string(),
        ));
    }

    // Get asset to calculate USD value
    let asset_repo = crate::repositories::asset::AssetRepository::new(
        payment_service.get_ref().get_pool().clone()
    );
    let asset = asset_repo
        .find_by_id(asset_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Asset {} not found", asset_id)))?;

    // Calculate USD value for the purchase
    // USD value = (asset valuation / total fractions) * fraction count
    let fraction_price = asset.valuation / Decimal::from(asset.fraction_count);
    let usd_value = fraction_price * Decimal::from(request.fraction_count);

    // STEP 1: Check investment eligibility (Requirement 3.5)
    let eligibility = limits_service
        .check_investment_eligibility(user_id, asset_id, usd_value)
        .await?;

    // If not eligible, return error with detailed explanation (Requirement 3.5)
    if !eligibility.eligible {
        return Err(AppError::ValidationError(format!(
            "Investment limit exceeded. {}",
            eligibility.reason.unwrap_or_else(|| "Unknown reason".to_string())
        )));
    }

    // STEP 2: Create payment with fraction locking
    let payment_response = payment_service
        .create_payment_with_lock(
            user_id,
            asset_id,
            request.fraction_count,
            payment_chain.clone(),
            usd_value,
        )
        .await?;

    // Build response with investment limit information (Requirement 3.6)
    let response = InitiatePaymentResponse {
        payment_id: payment_response.payment_id.clone(),
        address: payment_response.address,
        chain: format!("{:?}", payment_response.chain),
        amount_required: payment_response.amount_required.to_string(),
        usd_value: payment_response.usd_value.to_string(),
        expires_at: payment_response.expires_at.to_rfc3339(),
        price_snapshot: PriceSnapshotResponse {
            btc_usd: payment_response.price_snapshot.btc_usd.to_string(),
            eth_usd: payment_response.price_snapshot.eth_usd.to_string(),
            sol_usd: payment_response.price_snapshot.sol_usd.to_string(),
            timestamp: payment_response.price_snapshot.timestamp.to_rfc3339(),
        },
        investment_limit_info: InvestmentLimitInfo {
            eligible: eligibility.eligible,
            current_limit: eligibility.current_limit.to_string(),
            invested_amount: eligibility.invested_amount.to_string(),
            remaining_capacity: eligibility.remaining_capacity.to_string(),
            reason: eligibility.reason,
        },
    };

    Ok(HttpResponse::Ok().json(response))
}

/// Request to check investment eligibility before initiating payment
#[derive(Debug, Deserialize)]
pub struct CheckEligibilityRequest {
    pub asset_id: String,
    pub usd_amount: String,
}

/// Response for eligibility check
#[derive(Debug, Serialize)]
pub struct CheckEligibilityResponse {
    pub eligible: bool,
    pub current_limit: String,
    pub invested_amount: String,
    pub remaining_capacity: String,
    pub reason: Option<String>,
}

/// POST /api/payments/check-eligibility
/// 
/// Check if user is eligible to make an investment without initiating payment
/// 
/// This endpoint allows users to check their investment eligibility before
/// committing to a purchase. It returns their current limit, invested amount,
/// and remaining capacity.
/// 
/// Requirements:
/// - Requirement 3.6: Pre-purchase eligibility checking showing remaining capacity
/// 
/// Request body:
/// ```json
/// {
///   "asset_id": "uuid",
///   "usd_amount": "10000.00"
/// }
/// ```
/// 
/// Response:
/// - 200 OK: Eligibility information
/// - 400 Bad Request: Validation error
/// - 401 Unauthorized: Authentication required
/// - 404 Not Found: Asset does not exist
pub async fn check_eligibility(
    req: HttpRequest,
    limits_service: web::Data<InvestmentLimitsService>,
    request: web::Json<CheckEligibilityRequest>,
) -> Result<impl Responder, AppError> {
    // Verify user is authenticated
    let claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required to check eligibility".to_string())
    })?;

    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| {
        AppError::InternalError("Invalid user ID in token".to_string())
    })?;

    // Parse asset ID
    let asset_id = Uuid::parse_str(&request.asset_id).map_err(|_| {
        AppError::ValidationError(format!("Invalid asset ID: {}", request.asset_id))
    })?;

    // Parse USD amount
    let usd_amount = Decimal::from_str(&request.usd_amount).map_err(|_| {
        AppError::ValidationError(format!("Invalid USD amount: {}", request.usd_amount))
    })?;

    // Check eligibility
    let eligibility = limits_service
        .check_investment_eligibility(user_id, asset_id, usd_amount)
        .await?;

    let response = CheckEligibilityResponse {
        eligible: eligibility.eligible,
        current_limit: eligibility.current_limit.to_string(),
        invested_amount: eligibility.invested_amount.to_string(),
        remaining_capacity: eligibility.remaining_capacity.to_string(),
        reason: eligibility.reason,
    };

    Ok(HttpResponse::Ok().json(response))
}

/// GET /api/payments/:payment_id/status
/// 
/// Get payment status
/// 
/// Response:
/// - 200 OK: Payment status
/// - 404 Not Found: Payment does not exist
pub async fn get_payment_status(
    payment_service: web::Data<PaymentService>,
    payment_id: web::Path<String>,
) -> Result<impl Responder, AppError> {
    let payment = payment_service
        .get_payment_by_id(&payment_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Payment {} not found", payment_id)))?;

    #[derive(Serialize)]
    struct PaymentStatusResponse {
        payment_id: String,
        status: String,
        amount_required: String,
        amount_paid: Option<String>,
        usd_value: String,
        chain: String,
        tx_hash: Option<String>,
        finality_reached: bool,
        expires_at: String,
        created_at: String,
    }

    let response = PaymentStatusResponse {
        payment_id: payment.payment_id.clone(),
        status: format!("{:?}", payment.status),
        amount_required: payment.amount_required.to_string(),
        amount_paid: payment.amount_paid.map(|a| a.to_string()),
        usd_value: payment.usd_value.to_string(),
        chain: payment.payment_chain.clone(),
        tx_hash: payment.tx_hash.clone(),
        finality_reached: payment.finality_reached,
        expires_at: payment.expires_at.to_rfc3339(),
        created_at: payment.created_at.to_rfc3339(),
    };

    Ok(HttpResponse::Ok().json(response))
}

/// Configure payment routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::middleware::auth::AuthMiddleware;

    cfg.service(
        web::scope("/api/payments")
            .wrap(AuthMiddleware)
            .route("/initiate", web::post().to(initiate_payment))
            .route("/check-eligibility", web::post().to(check_eligibility))
            .route("/{payment_id}/status", web::get().to(get_payment_status)),
    );
}
