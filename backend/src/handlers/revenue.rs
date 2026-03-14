use crate::error::AppError;
use crate::middleware::auth::ClaimsExt;
use crate::models::revenue::{CoOwnerDistribution, CreateRevenueDistributionRequest, RevenueDistribution};
use crate::services::revenue::RevenueService;
use actix_web::{web, HttpRequest, HttpResponse, Responder};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Response for revenue distribution
#[derive(Debug, Serialize, Deserialize)]
pub struct RevenueDistributionResponse {
    pub id: String,
    pub asset_id: String,
    pub distribution_period: String,
    pub total_revenue: String,
    pub total_fees: String,
    pub distributable_amount: String,
    pub distribution_token: String,
    pub status: String,
    pub distributed_at: Option<String>,
    pub created_at: String,
}

impl From<RevenueDistribution> for RevenueDistributionResponse {
    fn from(distribution: RevenueDistribution) -> Self {
        Self {
            id: distribution.id.to_string(),
            asset_id: distribution.asset_id.to_string(),
            distribution_period: distribution.distribution_period,
            total_revenue: distribution.total_revenue.to_string(),
            total_fees: distribution.total_fees.to_string(),
            distributable_amount: distribution.distributable_amount.to_string(),
            distribution_token: distribution.distribution_token,
            status: distribution.status.to_string(),
            distributed_at: distribution.distributed_at.map(|dt| dt.to_rfc3339()),
            created_at: distribution.created_at.to_rfc3339(),
        }
    }
}

/// Request body for recording revenue
#[derive(Debug, Serialize, Deserialize)]
pub struct RecordRevenueRequest {
    pub distribution_period: String,
    pub total_revenue: String,
    pub total_fees: String,
    pub distribution_token: String,
}

/// POST /api/assets/:id/revenue
/// 
/// Record revenue for an asset (authenticated users only)
/// 
/// Validates:
/// - User is authenticated
/// - Asset exists
/// - Revenue amount is positive
/// - Total fees are non-negative
/// - Revenue is sufficient to cover fees
/// - Distribution period is not empty
/// - Distribution token is not empty
/// 
/// Request body:
/// ```json
/// {
///   "distribution_period": "2024-Q1",
///   "total_revenue": "10000.00",
///   "total_fees": "1000.00",
///   "distribution_token": "USDC"
/// }
/// ```
/// 
/// Response:
/// - 201 Created: Revenue successfully recorded
/// - 400 Bad Request: Validation error (negative revenue, insufficient revenue, etc.)
/// - 401 Unauthorized: Authentication required
/// - 404 Not Found: Asset does not exist
/// 
/// Requirements 8.1: Platform SHALL record income in the Asset's financial ledger
pub async fn record_revenue(
    req: HttpRequest,
    revenue_service: web::Data<RevenueService>,
    asset_id: web::Path<Uuid>,
    request: web::Json<RecordRevenueRequest>,
) -> Result<impl Responder, AppError> {
    // Verify user is authenticated
    let _claims = req.claims().ok_or_else(|| {
        AppError::Unauthorized("Authentication required to record revenue".to_string())
    })?;

    let asset_id = asset_id.into_inner();

    // Parse revenue amount
    let total_revenue = request
        .total_revenue
        .parse::<Decimal>()
        .map_err(|_| {
            AppError::ValidationError(format!(
                "Invalid total_revenue: {}",
                request.total_revenue
            ))
        })?;

    // Parse fees amount
    let total_fees = request.total_fees.parse::<Decimal>().map_err(|_| {
        AppError::ValidationError(format!("Invalid total_fees: {}", request.total_fees))
    })?;

    // Create request
    let create_request = CreateRevenueDistributionRequest {
        asset_id,
        distribution_period: request.distribution_period.clone(),
        total_revenue,
        total_fees,
        distribution_token: request.distribution_token.clone(),
    };

    // Record revenue
    let distribution = revenue_service.record_revenue(create_request).await?;

    let response = RevenueDistributionResponse::from(distribution);

    Ok(HttpResponse::Created().json(response))
}

/// GET /api/assets/:id/revenue
/// 
/// Get all revenue distributions for an asset (public endpoint)
/// 
/// Response:
/// - 200 OK: List of revenue distributions
/// - 404 Not Found: Asset does not exist
pub async fn get_asset_revenue(
    revenue_service: web::Data<RevenueService>,
    asset_id: web::Path<Uuid>,
) -> Result<impl Responder, AppError> {
    let distributions = revenue_service
        .get_asset_distributions(asset_id.into_inner())
        .await?;

    let responses: Vec<RevenueDistributionResponse> = distributions
        .into_iter()
        .map(RevenueDistributionResponse::from)
        .collect();

    Ok(HttpResponse::Ok().json(responses))
}

/// GET /api/assets/:id/revenue/total
/// 
/// Get total revenue for an asset (public endpoint)
/// 
/// Response:
/// - 200 OK: Total revenue amount
/// - 404 Not Found: Asset does not exist
#[derive(Debug, Serialize)]
pub struct TotalRevenueResponse {
    pub asset_id: String,
    pub total_revenue: String,
    pub total_distributed: String,
}

pub async fn get_total_revenue(
    revenue_service: web::Data<RevenueService>,
    asset_id: web::Path<Uuid>,
) -> Result<impl Responder, AppError> {
    let asset_id = asset_id.into_inner();

    let total_revenue = revenue_service.get_total_revenue(asset_id).await?;
    let total_distributed = revenue_service.get_total_distributed(asset_id).await?;

    let response = TotalRevenueResponse {
        asset_id: asset_id.to_string(),
        total_revenue: total_revenue.to_string(),
        total_distributed: total_distributed.to_string(),
    };

    Ok(HttpResponse::Ok().json(response))
}

/// GET /api/revenue/:id
/// 
/// Get revenue distribution by ID (public endpoint)
/// 
/// Response:
/// - 200 OK: Revenue distribution details
/// - 404 Not Found: Distribution does not exist
pub async fn get_distribution(
    revenue_service: web::Data<RevenueService>,
    distribution_id: web::Path<Uuid>,
) -> Result<impl Responder, AppError> {
    let distribution = revenue_service
        .get_distribution(distribution_id.into_inner())
        .await?;

    let response = RevenueDistributionResponse::from(distribution);

    Ok(HttpResponse::Ok().json(response))
}

/// GET /api/revenue/:id/co-owners
/// 
/// Get co-owner distributions for a revenue distribution (public endpoint)
/// 
/// Response:
/// - 200 OK: List of co-owner distributions
/// - 404 Not Found: Distribution does not exist
#[derive(Debug, Serialize, Deserialize)]
pub struct CoOwnerDistributionResponse {
    pub id: String,
    pub distribution_id: String,
    pub owner_address: String,
    pub ownership_percentage: String,
    pub distribution_amount: String,
    pub status: String,
    pub transferred_at: Option<String>,
    pub tx_hash: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<CoOwnerDistribution> for CoOwnerDistributionResponse {
    fn from(dist: CoOwnerDistribution) -> Self {
        Self {
            id: dist.id.to_string(),
            distribution_id: dist.distribution_id.to_string(),
            owner_address: dist.owner_address,
            ownership_percentage: dist.ownership_percentage.to_string(),
            distribution_amount: dist.distribution_amount.to_string(),
            status: dist.status.to_string(),
            transferred_at: dist.transferred_at.map(|dt| dt.to_rfc3339()),
            tx_hash: dist.tx_hash,
            created_at: dist.created_at.to_rfc3339(),
            updated_at: dist.updated_at.to_rfc3339(),
        }
    }
}

pub async fn get_co_owner_distributions(
    revenue_service: web::Data<RevenueService>,
    distribution_id: web::Path<Uuid>,
) -> Result<impl Responder, AppError> {
    let distributions = revenue_service
        .get_co_owner_distributions(distribution_id.into_inner())
        .await?;

    let responses: Vec<CoOwnerDistributionResponse> = distributions
        .into_iter()
        .map(CoOwnerDistributionResponse::from)
        .collect();

    Ok(HttpResponse::Ok().json(responses))
}

/// Configure revenue routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    use crate::middleware::auth::AuthMiddleware;

    cfg.service(
        web::scope("/api")
            // Asset revenue routes
            .service(
                web::resource("/assets/{id}/revenue")
                    // Protected route (require authentication)
                    .wrap(AuthMiddleware)
                    .route(web::post().to(record_revenue))
            )
            // Public routes
            .route("/assets/{id}/revenue", web::get().to(get_asset_revenue))
            .route("/assets/{id}/revenue/total", web::get().to(get_total_revenue))
            .route("/revenue/{id}", web::get().to(get_distribution))
            .route("/revenue/{id}/co-owners", web::get().to(get_co_owner_distributions)),
    );
}
