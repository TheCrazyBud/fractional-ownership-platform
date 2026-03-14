use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Market order status
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "VARCHAR", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OrderStatus {
    Active,
    Filled,
    Cancelled,
}

/// Market order in the secondary market
/// Requirements: 5.1, 5.2
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MarketOrder {
    pub id: Uuid,
    pub order_id: i64,
    pub seller_address: String,
    pub asset_id: Uuid,
    pub mint: String,
    pub escrow_account: String,
    pub amount: i64,
    pub price_per_token: i64,
    pub payment_token: String,
    pub status: OrderStatus,
    pub on_chain_order_address: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub filled_at: Option<DateTime<Utc>>,
    pub cancelled_at: Option<DateTime<Utc>>,
}

/// Request to create a sell order
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSellOrderRequest {
    pub asset_id: Uuid,
    pub amount: i64,
    pub price_per_token: i64,
    pub payment_token: String,
}

/// Response after creating a sell order
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSellOrderResponse {
    pub order: MarketOrder,
    pub transaction_signature: String,
}

/// Market order details for API responses
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketOrderDetails {
    pub id: Uuid,
    pub order_id: i64,
    pub seller_address: String,
    pub asset_id: Uuid,
    pub asset_title: String,
    pub mint: String,
    pub amount: i64,
    pub price_per_token: i64,
    pub total_price: i64,
    pub payment_token: String,
    pub status: OrderStatus,
    pub on_chain_order_address: String,
    pub created_at: DateTime<Utc>,
}

/// Request to buy tokens from a sell order
/// Requirements: 5.3, 5.4, 5.5, 5.6
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuyOrderRequest {
    /// Amount of tokens to buy (must be <= order amount)
    pub amount: i64,
    /// Payment chain to use (Bitcoin, Ethereum, Solana)
    pub payment_chain: String,
}

/// Response after buying tokens
/// Requirements: 5.3, 5.4, 5.5, 5.6
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuyOrderResponse {
    /// Updated order after purchase
    pub order: MarketOrder,
    /// Transaction signature on Solana
    pub transaction_signature: String,
    /// Payment details
    pub payment_details: BuyOrderPaymentDetails,
}

/// Payment details for buy order
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuyOrderPaymentDetails {
    /// Total payment amount (price_per_token * amount)
    pub total_payment: i64,
    /// Platform fee deducted
    pub platform_fee: i64,
    /// Amount sent to seller
    pub seller_proceeds: i64,
    /// Payment chain used
    pub payment_chain: String,
}
