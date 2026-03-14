use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Price history record for audit trail
/// 
/// This model stores all oracle price queries for compliance and dispute resolution.
/// Each record represents a single price query from a specific oracle source.
/// 
/// # Requirements
/// * Validates: Requirements 10.7 (Maintain price history for audit and dispute resolution)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PriceHistory {
    /// Unique identifier for this price history record
    pub id: Uuid,
    
    /// Currency pair (e.g., "BTC/USD", "ETH/USD", "SOL/USD")
    pub currency_pair: String,
    
    /// Price value in USD
    pub price: Decimal,
    
    /// Oracle source that provided this price
    /// Examples: "CoinGecko", "Binance", "Kraken", "Chainlink", "Pyth Network"
    pub source: String,
    
    /// Timestamp when the price was queried
    pub queried_at: DateTime<Utc>,
    
    /// Optional: If this price was part of an aggregation, this groups related queries
    pub aggregation_id: Option<Uuid>,
    
    /// Optional: Median price if this was part of an aggregation
    pub median_price: Option<Decimal>,
    
    /// Optional: Divergence percentage if part of aggregation
    pub divergence_percentage: Option<Decimal>,
    
    /// Optional: Whether manual review was required (divergence > 5%)
    pub requires_manual_review: Option<bool>,
    
    /// Optional: Associated payment ID if this price was used for a payment
    pub payment_id: Option<String>,
    
    /// Metadata for additional context (stored as JSON)
    pub metadata: Option<serde_json::Value>,
    
    /// Record creation timestamp
    pub created_at: DateTime<Utc>,
}

/// Request to create a new price history record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePriceHistory {
    /// Currency pair (e.g., "BTC/USD", "ETH/USD", "SOL/USD")
    pub currency_pair: String,
    
    /// Price value in USD
    pub price: Decimal,
    
    /// Oracle source that provided this price
    pub source: String,
    
    /// Optional: Timestamp when the price was queried (defaults to now)
    pub queried_at: Option<DateTime<Utc>>,
    
    /// Optional: If this price was part of an aggregation
    pub aggregation_id: Option<Uuid>,
    
    /// Optional: Median price if this was part of an aggregation
    pub median_price: Option<Decimal>,
    
    /// Optional: Divergence percentage if part of aggregation
    pub divergence_percentage: Option<Decimal>,
    
    /// Optional: Whether manual review was required
    pub requires_manual_review: Option<bool>,
    
    /// Optional: Associated payment ID
    pub payment_id: Option<String>,
    
    /// Optional: Metadata for additional context
    pub metadata: Option<serde_json::Value>,
}

/// Query parameters for retrieving price history
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceHistoryQuery {
    /// Filter by currency pair
    pub currency_pair: Option<String>,
    
    /// Filter by oracle source
    pub source: Option<String>,
    
    /// Filter by aggregation ID
    pub aggregation_id: Option<Uuid>,
    
    /// Filter by payment ID
    pub payment_id: Option<String>,
    
    /// Filter records requiring manual review
    pub requires_manual_review: Option<bool>,
    
    /// Start date for time range filter
    pub start_date: Option<DateTime<Utc>>,
    
    /// End date for time range filter
    pub end_date: Option<DateTime<Utc>>,
    
    /// Maximum number of records to return
    pub limit: Option<i64>,
    
    /// Offset for pagination
    pub offset: Option<i64>,
}

impl Default for PriceHistoryQuery {
    fn default() -> Self {
        Self {
            currency_pair: None,
            source: None,
            aggregation_id: None,
            payment_id: None,
            requires_manual_review: None,
            start_date: None,
            end_date: None,
            limit: Some(100), // Default limit
            offset: Some(0),
        }
    }
}

/// Aggregated price statistics for a currency pair
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceStatistics {
    /// Currency pair
    pub currency_pair: String,
    
    /// Average price over the period
    pub average_price: Decimal,
    
    /// Minimum price over the period
    pub min_price: Decimal,
    
    /// Maximum price over the period
    pub max_price: Decimal,
    
    /// Number of price queries
    pub query_count: i64,
    
    /// Start of the period
    pub period_start: DateTime<Utc>,
    
    /// End of the period
    pub period_end: DateTime<Utc>,
}
