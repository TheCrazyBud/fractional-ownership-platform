use crate::error::AppError;
use crate::middleware::auth::ClaimsExt;
use crate::models::market::{BuyOrderRequest, CreateSellOrderRequest};
use crate::services::market::MarketService;
use actix_web::{web, HttpRequest, HttpResponse};
use std::sync::Arc;

/// Handler for market endpoints
/// Requirements: 5.1, 5.2
pub struct MarketHandler {
    market_service: Arc<MarketService>,
}

impl MarketHandler {
    pub fn new(market_service: Arc<MarketService>) -> Self {
        Self { market_service }
    }

    /// Create a sell order
    /// POST /api/market/orders
    /// Requirements: 5.1, 5.2
    pub async fn create_sell_order(
        req: HttpRequest,
        request: web::Json<CreateSellOrderRequest>,
        market_service: web::Data<Arc<MarketService>>,
    ) -> Result<HttpResponse, AppError> {
        // Get claims from request (set by auth middleware)
        let claims = req
            .claims()
            .ok_or_else(|| AppError::Unauthorized("Authentication required".to_string()))?;

        // Get seller address from claims
        let seller_address = &claims.wallet_address;

        let response = market_service
            .create_sell_order(seller_address, request.into_inner())
            .await?;

        Ok(HttpResponse::Created().json(response))
    }

    /// Get order by ID
    /// GET /api/market/orders/:id
    pub async fn get_order(
        order_id: web::Path<uuid::Uuid>,
        market_service: web::Data<Arc<MarketService>>,
    ) -> Result<HttpResponse, AppError> {
        let order = market_service
            .get_order(*order_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Order not found".to_string()))?;

        Ok(HttpResponse::Ok().json(order))
    }

    /// Get active orders for an asset
    /// GET /api/market/orders/asset/:asset_id
    pub async fn get_orders_for_asset(
        asset_id: web::Path<uuid::Uuid>,
        market_service: web::Data<Arc<MarketService>>,
    ) -> Result<HttpResponse, AppError> {
        let orders = market_service
            .get_active_orders_for_asset(*asset_id)
            .await?;

        Ok(HttpResponse::Ok().json(orders))
    }

    /// Get orders by seller
    /// GET /api/market/orders/seller/:seller_address
    pub async fn get_orders_by_seller(
        seller_address: web::Path<String>,
        market_service: web::Data<Arc<MarketService>>,
    ) -> Result<HttpResponse, AppError> {
        let orders = market_service
            .get_orders_by_seller(&seller_address)
            .await?;

        Ok(HttpResponse::Ok().json(orders))
    }

    /// Buy tokens from a sell order
    /// POST /api/market/orders/:id/buy
    /// Requirements: 5.3, 5.4, 5.5, 5.6
    pub async fn buy_order(
        req: HttpRequest,
        order_id: web::Path<uuid::Uuid>,
        request: web::Json<BuyOrderRequest>,
        market_service: web::Data<Arc<MarketService>>,
    ) -> Result<HttpResponse, AppError> {
        // Get claims from request (set by auth middleware)
        let claims = req
            .claims()
            .ok_or_else(|| AppError::Unauthorized("Authentication required".to_string()))?;

        // Get buyer address from claims
        let buyer_address = &claims.wallet_address;

        let response = market_service
            .buy_order(*order_id, buyer_address, request.into_inner())
            .await?;

        Ok(HttpResponse::Ok().json(response))
    }
}

/// Configure market routes
pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/market")
            .route("/orders", web::post().to(MarketHandler::create_sell_order))
            .route("/orders/{id}", web::get().to(MarketHandler::get_order))
            .route("/orders/{id}/buy", web::post().to(MarketHandler::buy_order))
            .route(
                "/orders/asset/{asset_id}",
                web::get().to(MarketHandler::get_orders_for_asset),
            )
            .route(
                "/orders/seller/{seller_address}",
                web::get().to(MarketHandler::get_orders_by_seller),
            ),
    );
}
