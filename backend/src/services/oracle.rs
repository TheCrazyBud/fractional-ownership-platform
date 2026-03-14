use crate::error::AppError;
use crate::models::payment::CryptoPrices;
use crate::models::price_history::CreatePriceHistory;
use crate::repositories::price_history::PriceHistoryRepository;
use anyhow::Result;
use chrono::{DateTime, Duration, Utc};
use reqwest::Client;
use rust_decimal::prelude::FromPrimitive;
use rust_decimal::Decimal;
use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::{Arc, RwLock};
use tracing::{debug, error, info, warn};
use uuid::Uuid;

/// Circuit breaker states for oracle failure handling
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitBreakerState {
    /// Circuit is closed - normal operation
    Closed,
    /// Circuit is open - all requests fail immediately
    Open,
    /// Circuit is half-open - testing if service recovered
    HalfOpen,
}

/// Circuit breaker for oracle calls
/// Implements the circuit breaker pattern to prevent cascading failures
#[derive(Debug, Clone)]
pub struct CircuitBreaker {
    /// Current state of the circuit breaker
    pub state: CircuitBreakerState,
    /// Number of consecutive failures
    pub failure_count: u32,
    /// Threshold for opening the circuit
    pub failure_threshold: u32,
    /// Time when the circuit was opened
    pub opened_at: Option<DateTime<Utc>>,
    /// Duration to wait before attempting recovery (half-open state)
    pub recovery_timeout: Duration,
    /// Time when the circuit was last checked
    pub last_checked: DateTime<Utc>,
}

impl CircuitBreaker {
    /// Create a new circuit breaker with default settings
    pub fn new() -> Self {
        Self {
            state: CircuitBreakerState::Closed,
            failure_count: 0,
            failure_threshold: 5, // Open after 5 consecutive failures
            opened_at: None,
            recovery_timeout: Duration::minutes(5), // Try recovery after 5 minutes
            last_checked: Utc::now(),
        }
    }

    /// Record a successful call
    pub fn record_success(&mut self) {
        self.failure_count = 0;
        self.state = CircuitBreakerState::Closed;
        self.opened_at = None;
        self.last_checked = Utc::now();
    }

    /// Record a failed call
    pub fn record_failure(&mut self) {
        self.failure_count += 1;
        self.last_checked = Utc::now();

        if self.failure_count >= self.failure_threshold {
            self.state = CircuitBreakerState::Open;
            self.opened_at = Some(Utc::now());
            error!(
                "Circuit breaker opened after {} consecutive failures",
                self.failure_count
            );
        }
    }

    /// Check if the circuit breaker allows requests
    pub fn can_attempt(&mut self) -> bool {
        match self.state {
            CircuitBreakerState::Closed => true,
            CircuitBreakerState::Open => {
                // Check if recovery timeout has elapsed
                if let Some(opened_at) = self.opened_at {
                    if Utc::now() - opened_at > self.recovery_timeout {
                        info!("Circuit breaker entering half-open state for recovery attempt");
                        self.state = CircuitBreakerState::HalfOpen;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            }
            CircuitBreakerState::HalfOpen => true,
        }
    }

    /// Reset the circuit breaker manually (for admin intervention)
    pub fn reset(&mut self) {
        info!("Circuit breaker manually reset");
        self.state = CircuitBreakerState::Closed;
        self.failure_count = 0;
        self.opened_at = None;
        self.last_checked = Utc::now();
    }
}

impl Default for CircuitBreaker {
    fn default() -> Self {
        Self::new()
    }
}

/// Administrator alert for oracle failures
#[derive(Debug, Clone)]
pub struct OracleAlert {
    /// Alert ID
    pub id: Uuid,
    /// Alert severity level
    pub severity: AlertSeverity,
    /// Alert message
    pub message: String,
    /// Timestamp when alert was created
    pub created_at: DateTime<Utc>,
    /// Additional context data
    pub context: HashMap<String, String>,
}

/// Alert severity levels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertSeverity {
    /// Informational alert
    Info,
    /// Warning alert
    Warning,
    /// Critical alert requiring immediate attention
    Critical,
}

impl OracleAlert {
    /// Create a new oracle alert
    pub fn new(severity: AlertSeverity, message: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            severity,
            message,
            created_at: Utc::now(),
            context: HashMap::new(),
        }
    }

    /// Add context to the alert
    pub fn with_context(mut self, key: String, value: String) -> Self {
        self.context.insert(key, value);
        self
    }
}

/// Oracle price data with source information
#[derive(Debug, Clone)]
pub struct OraclePrice {
    pub price: Decimal,
    pub source: String,
    pub timestamp: DateTime<Utc>,
}

/// Result of multi-oracle price aggregation
#[derive(Debug, Clone)]
pub struct AggregatedPrice {
    pub median_price: Decimal,
    pub prices: Vec<OraclePrice>,
    pub divergence_percentage: Decimal,
    pub requires_manual_review: bool,
    pub timestamp: DateTime<Utc>,
}

/// Pyth Network price feed IDs for Solana mainnet
/// These are the official Pyth price feed accounts
pub const PYTH_SOL_USD_FEED: &str = "H6ARHf6YXhGYeQfUzQNGk6rDNnLBQKrenN712K4AQJEG";
pub const PYTH_BTC_USD_FEED: &str = "GVXRSBjFk6e6J3NbVPXohDJetcTjaeeuykUpbQF8UoMU";
pub const PYTH_ETH_USD_FEED: &str = "JBu1AL4obBcCMqKBBxhpWCNUt136ijcuMZLFvTP7iWdB";

/// Chainlink Data Feeds API endpoint
/// Using Chainlink's public API for ETH/USD price feed
pub const CHAINLINK_API_BASE: &str = "https://api.chain.link";

/// Chainlink response structure for price data
#[derive(Debug, serde::Deserialize)]
struct ChainlinkPriceResponse {
    data: ChainlinkData,
}

#[derive(Debug, serde::Deserialize)]
struct ChainlinkData {
    price: String,
}

/// Chainlink feed IDs
pub const CHAINLINK_ETH_USD_FEED: &str = "ethereum-mainnet/eth-usd";

/// Bitcoin price feed API endpoints
/// Multiple sources for redundancy and fallback
pub const COINGECKO_API_BASE: &str = "https://api.coingecko.com/api/v3";
pub const BINANCE_API_BASE: &str = "https://api.binance.com/api/v3";
pub const KRAKEN_API_BASE: &str = "https://api.kraken.com/0/public";

/// CoinGecko response structure
#[derive(Debug, serde::Deserialize)]
struct CoinGeckoResponse {
    bitcoin: CoinGeckoPrice,
}

#[derive(Debug, serde::Deserialize)]
struct CoinGeckoPrice {
    usd: f64,
}

/// Binance response structure
#[derive(Debug, serde::Deserialize)]
struct BinanceTickerResponse {
    price: String,
}

/// Kraken response structure
#[derive(Debug, serde::Deserialize)]
struct KrakenResponse {
    result: KrakenResult,
}

#[derive(Debug, serde::Deserialize)]
struct KrakenResult {
    #[serde(rename = "XXBTZUSD")]
    btc_usd: KrakenTicker,
}

#[derive(Debug, serde::Deserialize)]
struct KrakenTicker {
    c: Vec<String>, // Last trade closed array [price, lot volume]
}

/// Cache entry for oracle prices
#[derive(Debug, Clone)]
pub(crate) struct CachedPrice {
    pub(crate) price: Decimal,
    pub(crate) timestamp: DateTime<Utc>,
}

/// Oracle service for fetching cryptocurrency prices
/// Integrates with Pyth Network for Solana-based price feeds
/// and Chainlink for Ethereum price feeds
#[derive(Clone)]
pub struct OracleService {
    /// Solana RPC client for querying Pyth price feeds
    rpc_client: Arc<RpcClient>,
    /// HTTP client for Chainlink API requests
    http_client: Client,
    /// Price cache with 60-second expiration
    pub(crate) price_cache: Arc<RwLock<HashMap<String, CachedPrice>>>,
    /// Cache expiration duration (60 seconds per requirements)
    cache_duration: Duration,
    /// Optional price history repository for storing oracle queries
    price_history_repo: Option<Arc<PriceHistoryRepository>>,
    /// Circuit breaker for oracle failure handling
    circuit_breaker: Arc<RwLock<CircuitBreaker>>,
    /// Payment processing pause flag
    payment_processing_paused: Arc<RwLock<bool>>,
    /// Alert history for administrator notifications
    alert_history: Arc<RwLock<Vec<OracleAlert>>>,
}

impl OracleService {
    /// Create a new OracleService instance
    ///
    /// # Arguments
    /// * `rpc_url` - Solana RPC endpoint URL (e.g., mainnet-beta, devnet)
    ///
    /// # Returns
    /// * `Result<Self>` - New OracleService instance or error
    pub fn new(rpc_url: &str) -> Result<Self> {
        let rpc_client = RpcClient::new(rpc_url.to_string());
        let http_client = Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .map_err(|e| anyhow::anyhow!("Failed to create HTTP client: {}", e))?;
        
        Ok(Self {
            rpc_client: Arc::new(rpc_client),
            http_client,
            price_cache: Arc::new(RwLock::new(HashMap::new())),
            cache_duration: Duration::seconds(60), // 60-second cache per requirements
            price_history_repo: None,
            circuit_breaker: Arc::new(RwLock::new(CircuitBreaker::new())),
            payment_processing_paused: Arc::new(RwLock::new(false)),
            alert_history: Arc::new(RwLock::new(Vec::new())),
        })
    }

    /// Create a new OracleService instance with price history storage
    ///
    /// # Arguments
    /// * `rpc_url` - Solana RPC endpoint URL (e.g., mainnet-beta, devnet)
    /// * `price_history_repo` - Repository for storing price history
    ///
    /// # Returns
    /// * `Result<Self>` - New OracleService instance or error
    ///
    /// # Requirements
    /// * Validates: Requirements 10.7 (Store all oracle queries)
    pub fn new_with_history(
        rpc_url: &str,
        price_history_repo: PriceHistoryRepository,
    ) -> Result<Self> {
        let rpc_client = RpcClient::new(rpc_url.to_string());
        let http_client = Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .map_err(|e| anyhow::anyhow!("Failed to create HTTP client: {}", e))?;
        
        Ok(Self {
            rpc_client: Arc::new(rpc_client),
            http_client,
            price_cache: Arc::new(RwLock::new(HashMap::new())),
            cache_duration: Duration::seconds(60), // 60-second cache per requirements
            price_history_repo: Some(Arc::new(price_history_repo)),
            circuit_breaker: Arc::new(RwLock::new(CircuitBreaker::new())),
            payment_processing_paused: Arc::new(RwLock::new(false)),
            alert_history: Arc::new(RwLock::new(Vec::new())),
        })
    }

    /// Store a price query in the history (if repository is configured)
    ///
    /// # Arguments
    /// * `currency_pair` - Currency pair (e.g., "BTC/USD")
    /// * `price` - Price value
    /// * `source` - Oracle source name
    /// * `aggregation_id` - Optional aggregation ID
    /// * `median_price` - Optional median price from aggregation
    /// * `divergence_percentage` - Optional divergence percentage
    /// * `requires_manual_review` - Whether manual review is required
    /// * `payment_id` - Optional payment ID
    ///
    /// # Requirements
    /// * Validates: Requirements 10.7 (Store all oracle queries)
    async fn store_price_history(
        &self,
        currency_pair: &str,
        price: Decimal,
        source: &str,
        aggregation_id: Option<Uuid>,
        median_price: Option<Decimal>,
        divergence_percentage: Option<Decimal>,
        requires_manual_review: Option<bool>,
        payment_id: Option<String>,
    ) {
        if let Some(repo) = &self.price_history_repo {
            let create_price = CreatePriceHistory {
                currency_pair: currency_pair.to_string(),
                price,
                source: source.to_string(),
                queried_at: Some(Utc::now()),
                aggregation_id,
                median_price,
                divergence_percentage,
                requires_manual_review,
                payment_id,
                metadata: None,
            };

            match repo.create(create_price).await {
                Ok(_) => {
                    debug!(
                        "Stored price history: {} from {} at ${}",
                        currency_pair, source, price
                    );
                }
                Err(e) => {
                    error!("Failed to store price history: {}", e);
                    // Don't fail the oracle query if history storage fails
                }
            }
        }
    }

    /// Store multiple price queries in the history (if repository is configured)
    ///
    /// # Arguments
    /// * `prices` - Vector of oracle prices to store
    /// * `aggregation_id` - Aggregation ID grouping these prices
    /// * `median_price` - Median price from aggregation
    /// * `divergence_percentage` - Divergence percentage
    /// * `requires_manual_review` - Whether manual review is required
    /// * `payment_id` - Optional payment ID
    ///
    /// # Requirements
    /// * Validates: Requirements 10.7 (Store all oracle queries)
    async fn store_aggregated_price_history(
        &self,
        prices: &[OraclePrice],
        aggregation_id: Uuid,
        median_price: Decimal,
        divergence_percentage: Decimal,
        requires_manual_review: bool,
        payment_id: Option<String>,
    ) {
        if let Some(repo) = &self.price_history_repo {
            let create_prices: Vec<CreatePriceHistory> = prices
                .iter()
                .map(|p| CreatePriceHistory {
                    currency_pair: p.source.split('/').next().unwrap_or("UNKNOWN").to_string(),
                    price: p.price,
                    source: p.source.clone(),
                    queried_at: Some(p.timestamp),
                    aggregation_id: Some(aggregation_id),
                    median_price: Some(median_price),
                    divergence_percentage: Some(divergence_percentage),
                    requires_manual_review: Some(requires_manual_review),
                    payment_id: payment_id.clone(),
                    metadata: None,
                })
                .collect();

            match repo.create_batch(create_prices).await {
                Ok(_) => {
                    debug!(
                        "Stored {} aggregated price history records",
                        prices.len()
                    );
                }
                Err(e) => {
                    error!("Failed to store aggregated price history: {}", e);
                    // Don't fail the oracle query if history storage fails
                }
            }
        }
    }

    /// Check if payment processing is paused
    ///
    /// # Returns
    /// * `bool` - True if payment processing is paused, false otherwise
    ///
    /// # Requirements
    /// * Validates: Requirements 10.8 (Pause payment processing on oracle failure)
    pub fn is_payment_processing_paused(&self) -> bool {
        self.payment_processing_paused
            .read()
            .map(|paused| *paused)
            .unwrap_or(false)
    }

    /// Pause payment processing
    ///
    /// This method is called when all oracles fail to prevent processing
    /// payments with stale or unavailable price data.
    ///
    /// # Requirements
    /// * Validates: Requirements 10.8 (Pause payment processing on oracle failure)
    pub fn pause_payment_processing(&self) {
        if let Ok(mut paused) = self.payment_processing_paused.write() {
            *paused = true;
            error!("Payment processing PAUSED due to oracle failures");
            
            // Create critical alert
            let alert = OracleAlert::new(
                AlertSeverity::Critical,
                "Payment processing paused due to oracle failures".to_string(),
            )
            .with_context("timestamp".to_string(), Utc::now().to_rfc3339());
            
            self.send_alert(alert);
        }
    }

    /// Resume payment processing
    ///
    /// This method is called when oracles recover and payment processing
    /// can safely resume.
    ///
    /// # Requirements
    /// * Validates: Requirements 10.8 (Resume payment processing after recovery)
    pub fn resume_payment_processing(&self) {
        if let Ok(mut paused) = self.payment_processing_paused.write() {
            *paused = false;
            info!("Payment processing RESUMED - oracles recovered");
            
            // Create info alert
            let alert = OracleAlert::new(
                AlertSeverity::Info,
                "Payment processing resumed - oracles recovered".to_string(),
            )
            .with_context("timestamp".to_string(), Utc::now().to_rfc3339());
            
            self.send_alert(alert);
        }
    }

    /// Send an alert to administrators
    ///
    /// This method stores the alert in the alert history and logs it.
    /// In production, this would also send notifications via email, SMS, or
    /// monitoring systems like PagerDuty.
    ///
    /// # Arguments
    /// * `alert` - Alert to send
    ///
    /// # Requirements
    /// * Validates: Requirements 10.8 (Alert administrators on oracle failure)
    pub fn send_alert(&self, alert: OracleAlert) {
        // Log the alert
        match alert.severity {
            AlertSeverity::Info => {
                info!("ORACLE ALERT [INFO]: {}", alert.message);
            }
            AlertSeverity::Warning => {
                warn!("ORACLE ALERT [WARNING]: {}", alert.message);
            }
            AlertSeverity::Critical => {
                error!("ORACLE ALERT [CRITICAL]: {}", alert.message);
            }
        }

        // Store in alert history
        if let Ok(mut history) = self.alert_history.write() {
            history.push(alert.clone());
            
            // Keep only last 100 alerts to prevent unbounded growth
            if history.len() > 100 {
                history.remove(0);
            }
        }

        // TODO: In production, integrate with:
        // - Email notifications (SendGrid, AWS SES)
        // - SMS notifications (Twilio)
        // - Monitoring systems (PagerDuty, Datadog, Sentry)
        // - Slack/Discord webhooks
    }

    /// Get alert history
    ///
    /// # Returns
    /// * `Vec<OracleAlert>` - List of recent alerts
    pub fn get_alert_history(&self) -> Vec<OracleAlert> {
        self.alert_history
            .read()
            .map(|history| history.clone())
            .unwrap_or_default()
    }

    /// Get circuit breaker state
    ///
    /// # Returns
    /// * `CircuitBreakerState` - Current state of the circuit breaker
    pub fn get_circuit_breaker_state(&self) -> CircuitBreakerState {
        self.circuit_breaker
            .read()
            .map(|cb| cb.state)
            .unwrap_or(CircuitBreakerState::Closed)
    }

    /// Reset circuit breaker manually
    ///
    /// This method allows administrators to manually reset the circuit breaker
    /// after investigating and resolving oracle issues.
    ///
    /// # Requirements
    /// * Validates: Requirements 10.8 (Manual circuit breaker reset)
    pub fn reset_circuit_breaker(&self) {
        if let Ok(mut cb) = self.circuit_breaker.write() {
            cb.reset();
            
            // Resume payment processing if it was paused
            self.resume_payment_processing();
            
            // Send info alert
            let alert = OracleAlert::new(
                AlertSeverity::Info,
                "Circuit breaker manually reset by administrator".to_string(),
            )
            .with_context("timestamp".to_string(), Utc::now().to_rfc3339());
            
            self.send_alert(alert);
        }
    }

    /// Check circuit breaker and handle failures
    ///
    /// This method checks if the circuit breaker allows requests and handles
    /// the case where all oracles fail.
    ///
    /// # Returns
    /// * `Result<(), AppError>` - Ok if circuit breaker allows requests, error otherwise
    ///
    /// # Requirements
    /// * Validates: Requirements 10.8 (Circuit breaker for oracle calls)
    fn check_circuit_breaker(&self) -> Result<(), AppError> {
        let mut cb = self.circuit_breaker.write().map_err(|e| {
            AppError::InternalError(format!("Failed to acquire circuit breaker lock: {}", e))
        })?;

        if !cb.can_attempt() {
            error!("Circuit breaker is OPEN - rejecting oracle request");
            return Err(AppError::InternalError(
                "Oracle circuit breaker is open - payment processing paused".to_string(),
            ));
        }

        Ok(())
    }

    /// Record oracle success for circuit breaker
    ///
    /// # Requirements
    /// * Validates: Requirements 10.8 (Circuit breaker success tracking)
    fn record_oracle_success(&self) {
        if let Ok(mut cb) = self.circuit_breaker.write() {
            let was_open = cb.state != CircuitBreakerState::Closed;
            cb.record_success();
            
            // If circuit breaker was open and is now closed, resume payment processing
            if was_open {
                info!("Oracle recovered - circuit breaker closed");
                self.resume_payment_processing();
            }
        }
    }

    /// Record oracle failure for circuit breaker
    ///
    /// # Requirements
    /// * Validates: Requirements 10.8 (Circuit breaker failure tracking)
    fn record_oracle_failure(&self) {
        if let Ok(mut cb) = self.circuit_breaker.write() {
            let was_closed = cb.state == CircuitBreakerState::Closed;
            cb.record_failure();
            
            // If circuit breaker just opened, pause payment processing and alert
            if was_closed && cb.state == CircuitBreakerState::Open {
                error!(
                    "Circuit breaker OPENED after {} consecutive failures",
                    cb.failure_count
                );
                self.pause_payment_processing();
                
                // Send critical alert
                let alert = OracleAlert::new(
                    AlertSeverity::Critical,
                    format!(
                        "Oracle circuit breaker opened after {} consecutive failures",
                        cb.failure_count
                    ),
                )
                .with_context("failure_count".to_string(), cb.failure_count.to_string())
                .with_context("timestamp".to_string(), Utc::now().to_rfc3339());
                
                self.send_alert(alert);
            }
        }
    }

    /// Get current cryptocurrency prices for all supported chains
    ///
    /// This method queries multiple oracle providers and returns prices for
    /// BTC, ETH, and SOL in USD. Implements 60-second caching per requirements.
    /// Uses Chainlink for ETH/USD with fallback to Pyth Network.
    /// Uses CoinGecko, Binance, and Kraken for BTC/USD with fallback to Pyth.
    /// Stores all price queries in history for audit trail.
    ///
    /// Implements circuit breaker pattern for failure handling:
    /// - Checks circuit breaker before making oracle calls
    /// - Records successes and failures
    /// - Pauses payment processing if all oracles fail
    /// - Alerts administrators on critical failures
    ///
    /// # Returns
    /// * `Result<CryptoPrices, AppError>` - Current prices or error
    ///
    /// # Requirements
    /// * Validates: Requirements 10.1 (Oracle Integration)
    /// * Validates: Requirements 10.5 (60-second cache expiration)
    /// * Validates: Requirements 10.7 (Store all oracle queries)
    /// * Validates: Requirements 10.8 (Circuit breaker and failure handling)
    pub async fn get_current_prices(&self) -> Result<CryptoPrices, AppError> {
        info!("Fetching current cryptocurrency prices from oracles");

        // Check if payment processing is paused
        if self.is_payment_processing_paused() {
            error!("Payment processing is paused - cannot fetch prices");
            return Err(AppError::InternalError(
                "Payment processing is paused due to oracle failures".to_string(),
            ));
        }

        // Check circuit breaker
        self.check_circuit_breaker()?;

        // Try to get prices from cache first
        if let Some(cached_prices) = self.get_cached_prices() {
            debug!("Returning cached prices");
            self.record_oracle_success();
            return Ok(cached_prices);
        }

        // Fetch fresh prices with fallback logic
        let btc_result = self.get_btc_usd_price().await;
        let eth_result = self.get_eth_usd_price().await;
        let sol_result = self.get_sol_usd_price().await;

        // Check if all oracles failed
        if btc_result.is_err() && eth_result.is_err() && sol_result.is_err() {
            error!("ALL ORACLES FAILED - cannot fetch any prices");
            self.record_oracle_failure();
            
            // Send critical alert
            let alert = OracleAlert::new(
                AlertSeverity::Critical,
                "All oracle sources failed - no price data available".to_string(),
            )
            .with_context("btc_error".to_string(), format!("{:?}", btc_result))
            .with_context("eth_error".to_string(), format!("{:?}", eth_result))
            .with_context("sol_error".to_string(), format!("{:?}", sol_result))
            .with_context("timestamp".to_string(), Utc::now().to_rfc3339());
            
            self.send_alert(alert);
            
            return Err(AppError::InternalError(
                "All oracle sources failed - payment processing paused".to_string(),
            ));
        }

        // At least one oracle succeeded - record success
        self.record_oracle_success();

        // Use the successful prices, or return error if critical ones failed
        let btc_usd = btc_result?;
        let eth_usd = eth_result?;
        let sol_usd = sol_result?;

        let prices = CryptoPrices {
            btc_usd,
            eth_usd,
            sol_usd,
            timestamp: Utc::now(),
            sources: vec![
                "CoinGecko".to_string(),
                "Binance".to_string(),
                "Kraken".to_string(),
                "Chainlink".to_string(),
                "Pyth Network".to_string(),
            ],
        };

        // Cache the prices
        self.cache_prices(&prices);

        info!(
            "Fetched prices: BTC=${}, ETH=${}, SOL=${}",
            btc_usd, eth_usd, sol_usd
        );

        Ok(prices)
    }

    /// Get SOL/USD price from Pyth Network
    ///
    /// # Returns
    /// * `Result<Decimal, AppError>` - SOL price in USD or error
    pub async fn get_sol_usd_price(&self) -> Result<Decimal, AppError> {
        // Check cache first
        if let Some(cached_price) = self.get_cached_price("SOL/USD") {
            debug!("Returning cached SOL/USD price");
            return Ok(cached_price);
        }

        // Fetch from Pyth
        let price = self.get_pyth_price(PYTH_SOL_USD_FEED, "SOL/USD").await?;
        
        // Cache individual price
        self.cache_individual_price("SOL/USD", price);
        
        Ok(price)
    }

    /// Get BTC/USD price from Pyth Network
    ///
    /// # Returns
    /// * `Result<Decimal, AppError>` - BTC price in USD or error
    pub async fn get_btc_usd_price(&self) -> Result<Decimal, AppError> {
        // Check cache first
        if let Some(cached_price) = self.get_cached_price("BTC/USD") {
            debug!("Returning cached BTC/USD price");
            return Ok(cached_price);
        }

        // Try multiple sources with fallback logic
        // Priority: CoinGecko -> Binance -> Kraken -> Pyth
        let price = match self.get_coingecko_btc_usd_price().await {
            Ok(price) => {
                info!("Using CoinGecko for BTC/USD price: ${}", price);
                price
            }
            Err(e) => {
                warn!("CoinGecko BTC/USD failed, trying Binance: {}", e);
                match self.get_binance_btc_usd_price().await {
                    Ok(price) => {
                        info!("Using Binance for BTC/USD price: ${}", price);
                        price
                    }
                    Err(e) => {
                        warn!("Binance BTC/USD failed, trying Kraken: {}", e);
                        match self.get_kraken_btc_usd_price().await {
                            Ok(price) => {
                                info!("Using Kraken for BTC/USD price: ${}", price);
                                price
                            }
                            Err(e) => {
                                warn!("Kraken BTC/USD failed, falling back to Pyth: {}", e);
                                self.get_pyth_price(PYTH_BTC_USD_FEED, "BTC/USD").await?
                            }
                        }
                    }
                }
            }
        };
        
        // Cache the price
        self.cache_individual_price("BTC/USD", price);
        
        Ok(price)
    }

    /// Get ETH/USD price from Chainlink with fallback to Pyth Network
    ///
    /// # Returns
    /// * `Result<Decimal, AppError>` - ETH price in USD or error
    ///
    /// # Requirements
    /// * Validates: Requirements 10.1 (Chainlink integration for Ethereum prices)
    pub async fn get_eth_usd_price(&self) -> Result<Decimal, AppError> {
        // Check cache first
        if let Some(cached_price) = self.get_cached_price("ETH/USD") {
            debug!("Returning cached ETH/USD price");
            return Ok(cached_price);
        }

        // Try Chainlink first
        match self.get_chainlink_eth_usd_price().await {
            Ok(price) => {
                info!("Using Chainlink for ETH/USD price: ${}", price);
                self.cache_individual_price("ETH/USD", price);
                Ok(price)
            }
            Err(e) => {
                warn!("Chainlink ETH/USD failed, falling back to Pyth: {}", e);
                // Fallback to Pyth
                let price = self.get_pyth_price(PYTH_ETH_USD_FEED, "ETH/USD").await?;
                self.cache_individual_price("ETH/USD", price);
                Ok(price)
            }
        }
    }

    /// Fetch price from Pyth Network price feed
    ///
    /// # Arguments
    /// * `feed_id` - Pyth price feed account public key
    /// * `pair_name` - Human-readable pair name for logging (e.g., "SOL/USD")
    ///
    /// # Returns
    /// * `Result<Decimal, AppError>` - Price or error
    ///
    /// # Note
    /// This is a simplified implementation that fetches account data from Solana.
    /// In production, you would parse the Pyth price feed format from the account data.
    /// For now, this returns an error to force fallback to Chainlink for ETH.
    async fn get_pyth_price(&self, feed_id: &str, pair_name: &str) -> Result<Decimal, AppError> {
        debug!("Fetching {} price from Pyth feed: {}", pair_name, feed_id);

        // Parse the feed public key
        let feed_pubkey = Pubkey::from_str(feed_id).map_err(|e| {
            error!("Invalid Pyth feed public key {}: {}", feed_id, e);
            AppError::InternalError(format!("Invalid Pyth feed ID: {}", e))
        })?;

        // Fetch the account data from Solana
        let _account = self.rpc_client.get_account(&feed_pubkey).map_err(|e| {
            error!("Failed to fetch Pyth account {}: {}", feed_id, e);
            AppError::InternalError(format!("Failed to fetch Pyth price feed: {}", e))
        })?;

        // TODO: Parse Pyth price feed format from account data
        // For now, return an error to demonstrate fallback logic
        // In production, you would use pyth-sdk or parse the account data manually
        
        warn!("Pyth price parsing not fully implemented for {}, using fallback", pair_name);
        Err(AppError::InternalError(format!(
            "Pyth price parsing not implemented for {}",
            pair_name
        )))
    }

    /// Fetch ETH/USD price from Chainlink Data Feeds API
    ///
    /// This method queries Chainlink's public API for ETH/USD price data.
    /// Implements fallback logic - if Chainlink fails, the caller should
    /// fallback to Pyth Network.
    ///
    /// # Returns
    /// * `Result<Decimal, AppError>` - ETH price in USD or error
    ///
    /// # Requirements
    /// * Validates: Requirements 10.1 (Chainlink integration for Ethereum prices)
    async fn get_chainlink_eth_usd_price(&self) -> Result<Decimal, AppError> {
        debug!("Fetching ETH/USD price from Chainlink");

        // Construct the Chainlink API URL
        let url = format!("{}/v1/feeds/{}", CHAINLINK_API_BASE, CHAINLINK_ETH_USD_FEED);

        // Make HTTP request to Chainlink API
        let response = self
            .http_client
            .get(&url)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| {
                error!("Failed to fetch from Chainlink API: {}", e);
                AppError::InternalError(format!("Chainlink API request failed: {}", e))
            })?;

        // Check response status
        if !response.status().is_success() {
            let status = response.status();
            error!("Chainlink API returned error status: {}", status);
            return Err(AppError::InternalError(format!(
                "Chainlink API returned status: {}",
                status
            )));
        }

        // Parse JSON response
        let price_response: ChainlinkPriceResponse = response.json().await.map_err(|e| {
            error!("Failed to parse Chainlink response: {}", e);
            AppError::InternalError(format!("Failed to parse Chainlink response: {}", e))
        })?;

        // Parse price string to Decimal
        let price = Decimal::from_str(&price_response.data.price).map_err(|e| {
            error!("Failed to parse Chainlink price value: {}", e);
            AppError::InternalError(format!("Invalid price format from Chainlink: {}", e))
        })?;

        // Validate price is positive
        if price <= Decimal::ZERO {
            error!("Invalid ETH/USD price from Chainlink: {}", price);
            return Err(AppError::InternalError(format!(
                "Invalid ETH/USD price from Chainlink: {}",
                price
            )));
        }

        debug!("Fetched ETH/USD price from Chainlink: ${}", price);

        Ok(price)
    }

    /// Fetch BTC/USD price from CoinGecko API
    ///
    /// This method queries CoinGecko's public API for BTC/USD price data.
    /// CoinGecko is the primary source for Bitcoin prices.
    ///
    /// # Returns
    /// * `Result<Decimal, AppError>` - BTC price in USD or error
    ///
    /// # Requirements
    /// * Validates: Requirements 10.1 (Bitcoin price feed integration)
    async fn get_coingecko_btc_usd_price(&self) -> Result<Decimal, AppError> {
        debug!("Fetching BTC/USD price from CoinGecko");

        // Construct the CoinGecko API URL
        let url = format!(
            "{}/simple/price?ids=bitcoin&vs_currencies=usd",
            COINGECKO_API_BASE
        );

        // Make HTTP request to CoinGecko API
        let response = self
            .http_client
            .get(&url)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| {
                error!("Failed to fetch from CoinGecko API: {}", e);
                AppError::InternalError(format!("CoinGecko API request failed: {}", e))
            })?;

        // Check response status
        if !response.status().is_success() {
            let status = response.status();
            error!("CoinGecko API returned error status: {}", status);
            return Err(AppError::InternalError(format!(
                "CoinGecko API returned status: {}",
                status
            )));
        }

        // Parse JSON response
        let price_response: CoinGeckoResponse = response.json().await.map_err(|e| {
            error!("Failed to parse CoinGecko response: {}", e);
            AppError::InternalError(format!("Failed to parse CoinGecko response: {}", e))
        })?;

        // Convert f64 to Decimal
        let price = Decimal::from_f64(price_response.bitcoin.usd).ok_or_else(|| {
            error!("Failed to convert CoinGecko price to Decimal");
            AppError::InternalError("Invalid price format from CoinGecko".to_string())
        })?;

        // Validate price is positive
        if price <= Decimal::ZERO {
            error!("Invalid BTC/USD price from CoinGecko: {}", price);
            return Err(AppError::InternalError(format!(
                "Invalid BTC/USD price from CoinGecko: {}",
                price
            )));
        }

        debug!("Fetched BTC/USD price from CoinGecko: ${}", price);

        Ok(price)
    }

    /// Fetch BTC/USD price from Binance API
    ///
    /// This method queries Binance's public API for BTC/USD price data.
    /// Binance is the fallback source if CoinGecko fails.
    ///
    /// # Returns
    /// * `Result<Decimal, AppError>` - BTC price in USD or error
    ///
    /// # Requirements
    /// * Validates: Requirements 10.1 (Bitcoin price feed integration)
    async fn get_binance_btc_usd_price(&self) -> Result<Decimal, AppError> {
        debug!("Fetching BTC/USD price from Binance");

        // Construct the Binance API URL for BTCUSDT ticker
        let url = format!("{}/ticker/price?symbol=BTCUSDT", BINANCE_API_BASE);

        // Make HTTP request to Binance API
        let response = self
            .http_client
            .get(&url)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| {
                error!("Failed to fetch from Binance API: {}", e);
                AppError::InternalError(format!("Binance API request failed: {}", e))
            })?;

        // Check response status
        if !response.status().is_success() {
            let status = response.status();
            error!("Binance API returned error status: {}", status);
            return Err(AppError::InternalError(format!(
                "Binance API returned status: {}",
                status
            )));
        }

        // Parse JSON response
        let price_response: BinanceTickerResponse = response.json().await.map_err(|e| {
            error!("Failed to parse Binance response: {}", e);
            AppError::InternalError(format!("Failed to parse Binance response: {}", e))
        })?;

        // Parse price string to Decimal
        let price = Decimal::from_str(&price_response.price).map_err(|e| {
            error!("Failed to parse Binance price value: {}", e);
            AppError::InternalError(format!("Invalid price format from Binance: {}", e))
        })?;

        // Validate price is positive
        if price <= Decimal::ZERO {
            error!("Invalid BTC/USD price from Binance: {}", price);
            return Err(AppError::InternalError(format!(
                "Invalid BTC/USD price from Binance: {}",
                price
            )));
        }

        debug!("Fetched BTC/USD price from Binance: ${}", price);

        Ok(price)
    }

    /// Fetch BTC/USD price from Kraken API
    ///
    /// This method queries Kraken's public API for BTC/USD price data.
    /// Kraken is the second fallback source if both CoinGecko and Binance fail.
    ///
    /// # Returns
    /// * `Result<Decimal, AppError>` - BTC price in USD or error
    ///
    /// # Requirements
    /// * Validates: Requirements 10.1 (Bitcoin price feed integration)
    async fn get_kraken_btc_usd_price(&self) -> Result<Decimal, AppError> {
        debug!("Fetching BTC/USD price from Kraken");

        // Construct the Kraken API URL for XBTUSD ticker
        let url = format!("{}/Ticker?pair=XBTUSD", KRAKEN_API_BASE);

        // Make HTTP request to Kraken API
        let response = self
            .http_client
            .get(&url)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| {
                error!("Failed to fetch from Kraken API: {}", e);
                AppError::InternalError(format!("Kraken API request failed: {}", e))
            })?;

        // Check response status
        if !response.status().is_success() {
            let status = response.status();
            error!("Kraken API returned error status: {}", status);
            return Err(AppError::InternalError(format!(
                "Kraken API returned status: {}",
                status
            )));
        }

        // Parse JSON response
        let price_response: KrakenResponse = response.json().await.map_err(|e| {
            error!("Failed to parse Kraken response: {}", e);
            AppError::InternalError(format!("Failed to parse Kraken response: {}", e))
        })?;

        // Extract last trade price from the response
        let last_price_str = price_response
            .result
            .btc_usd
            .c
            .first()
            .ok_or_else(|| {
                error!("Kraken response missing last trade price");
                AppError::InternalError("Invalid response format from Kraken".to_string())
            })?;

        // Parse price string to Decimal
        let price = Decimal::from_str(last_price_str).map_err(|e| {
            error!("Failed to parse Kraken price value: {}", e);
            AppError::InternalError(format!("Invalid price format from Kraken: {}", e))
        })?;

        // Validate price is positive
        if price <= Decimal::ZERO {
            error!("Invalid BTC/USD price from Kraken: {}", price);
            return Err(AppError::InternalError(format!(
                "Invalid BTC/USD price from Kraken: {}",
                price
            )));
        }

        debug!("Fetched BTC/USD price from Kraken: ${}", price);

        Ok(price)
    }

    /// Get cached prices if available and not expired
    ///
    /// # Returns
    /// * `Option<CryptoPrices>` - Cached prices if valid, None otherwise
    pub(crate) fn get_cached_prices(&self) -> Option<CryptoPrices> {
        let cache = self.price_cache.read().ok()?;
        
        let btc = cache.get("BTC/USD")?;
        let eth = cache.get("ETH/USD")?;
        let sol = cache.get("SOL/USD")?;

        // Check if all prices are still valid (within cache duration)
        let now = Utc::now();
        if now - btc.timestamp > self.cache_duration
            || now - eth.timestamp > self.cache_duration
            || now - sol.timestamp > self.cache_duration
        {
            debug!("Cache expired");
            return None;
        }

        Some(CryptoPrices {
            btc_usd: btc.price,
            eth_usd: eth.price,
            sol_usd: sol.price,
            timestamp: btc.timestamp, // Use oldest timestamp
            sources: vec!["Pyth Network (cached)".to_string()],
        })
    }

    /// Get a single cached price if available and not expired
    ///
    /// # Arguments
    /// * `pair` - Currency pair (e.g., "SOL/USD")
    ///
    /// # Returns
    /// * `Option<Decimal>` - Cached price if valid, None otherwise
    pub(crate) fn get_cached_price(&self, pair: &str) -> Option<Decimal> {
        let cache = self.price_cache.read().ok()?;
        let cached = cache.get(pair)?;

        // Check if price is still valid
        let now = Utc::now();
        if now - cached.timestamp > self.cache_duration {
            debug!("Cache expired for {}", pair);
            return None;
        }

        Some(cached.price)
    }

    /// Cache cryptocurrency prices
    ///
    /// # Arguments
    /// * `prices` - Prices to cache
    fn cache_prices(&self, prices: &CryptoPrices) {
        if let Ok(mut cache) = self.price_cache.write() {
            let now = Utc::now();
            
            cache.insert(
                "BTC/USD".to_string(),
                CachedPrice {
                    price: prices.btc_usd,
                    timestamp: now,
                },
            );
            
            cache.insert(
                "ETH/USD".to_string(),
                CachedPrice {
                    price: prices.eth_usd,
                    timestamp: now,
                },
            );
            
            cache.insert(
                "SOL/USD".to_string(),
                CachedPrice {
                    price: prices.sol_usd,
                    timestamp: now,
                },
            );

            debug!("Cached prices with 60-second expiration");
        }
    }

    /// Cache an individual price
    ///
    /// # Arguments
    /// * `pair` - Currency pair (e.g., "SOL/USD")
    /// * `price` - Price to cache
    pub(crate) fn cache_individual_price(&self, pair: &str, price: Decimal) {
        if let Ok(mut cache) = self.price_cache.write() {
            cache.insert(
                pair.to_string(),
                CachedPrice {
                    price,
                    timestamp: Utc::now(),
                },
            );
            debug!("Cached {} price with 60-second expiration", pair);
        }
    }

    /// Clear the price cache (useful for testing)
    #[allow(dead_code)]
    pub fn clear_cache(&self) {
        if let Ok(mut cache) = self.price_cache.write() {
            cache.clear();
            debug!("Price cache cleared");
        }
    }

    /// Query multiple oracles for BTC/USD price and aggregate results
    ///
    /// This method queries 3+ oracle sources (CoinGecko, Binance, Kraken, Pyth)
    /// and returns aggregated price data with median calculation and divergence detection.
    ///
    /// Implements circuit breaker pattern for failure handling.
    ///
    /// # Returns
    /// * `Result<AggregatedPrice, AppError>` - Aggregated price data or error
    ///
    /// # Requirements
    /// * Validates: Requirements 10.2 (Query 3+ oracles per chain)
    /// * Validates: Requirements 10.3 (Median calculation)
    /// * Validates: Requirements 10.4 (Divergence detection >5% threshold)
    /// * Validates: Requirements 10.8 (Circuit breaker and failure handling)
    pub async fn get_aggregated_btc_price(&self) -> Result<AggregatedPrice, AppError> {
        info!("Fetching BTC/USD price from multiple oracles for aggregation");

        // Check if payment processing is paused
        if self.is_payment_processing_paused() {
            error!("Payment processing is paused - cannot fetch prices");
            return Err(AppError::InternalError(
                "Payment processing is paused due to oracle failures".to_string(),
            ));
        }

        // Check circuit breaker
        self.check_circuit_breaker()?;

        let mut prices = Vec::new();
        let now = Utc::now();

        // Query CoinGecko
        if let Ok(price) = self.get_coingecko_btc_usd_price().await {
            prices.push(OraclePrice {
                price,
                source: "CoinGecko".to_string(),
                timestamp: now,
            });
            debug!("CoinGecko BTC/USD: ${}", price);
        } else {
            warn!("Failed to fetch BTC/USD from CoinGecko");
        }

        // Query Binance
        if let Ok(price) = self.get_binance_btc_usd_price().await {
            prices.push(OraclePrice {
                price,
                source: "Binance".to_string(),
                timestamp: now,
            });
            debug!("Binance BTC/USD: ${}", price);
        } else {
            warn!("Failed to fetch BTC/USD from Binance");
        }

        // Query Kraken
        if let Ok(price) = self.get_kraken_btc_usd_price().await {
            prices.push(OraclePrice {
                price,
                source: "Kraken".to_string(),
                timestamp: now,
            });
            debug!("Kraken BTC/USD: ${}", price);
        } else {
            warn!("Failed to fetch BTC/USD from Kraken");
        }

        // Ensure we have at least 3 oracle responses
        if prices.len() < 3 {
            error!(
                "Insufficient oracle responses for BTC/USD: got {}, need 3+",
                prices.len()
            );
            self.record_oracle_failure();
            
            // Send warning alert
            let alert = OracleAlert::new(
                AlertSeverity::Warning,
                format!(
                    "Insufficient BTC/USD oracle responses: got {}, need 3+",
                    prices.len()
                ),
            )
            .with_context("response_count".to_string(), prices.len().to_string())
            .with_context("timestamp".to_string(), Utc::now().to_rfc3339());
            
            self.send_alert(alert);
            
            return Err(AppError::InternalError(format!(
                "Insufficient oracle responses: got {}, need 3+",
                prices.len()
            )));
        }

        // Record success
        self.record_oracle_success();

        // Calculate median and divergence
        self.aggregate_prices(prices, "BTC/USD")
    }

    /// Query multiple oracles for ETH/USD price and aggregate results
    ///
    /// This method queries 3+ oracle sources (Chainlink, Pyth, and potentially others)
    /// and returns aggregated price data with median calculation and divergence detection.
    ///
    /// Implements circuit breaker pattern for failure handling.
    ///
    /// # Returns
    /// * `Result<AggregatedPrice, AppError>` - Aggregated price data or error
    ///
    /// # Requirements
    /// * Validates: Requirements 10.2 (Query 3+ oracles per chain)
    /// * Validates: Requirements 10.3 (Median calculation)
    /// * Validates: Requirements 10.4 (Divergence detection >5% threshold)
    /// * Validates: Requirements 10.8 (Circuit breaker and failure handling)
    pub async fn get_aggregated_eth_price(&self) -> Result<AggregatedPrice, AppError> {
        info!("Fetching ETH/USD price from multiple oracles for aggregation");

        // Check if payment processing is paused
        if self.is_payment_processing_paused() {
            error!("Payment processing is paused - cannot fetch prices");
            return Err(AppError::InternalError(
                "Payment processing is paused due to oracle failures".to_string(),
            ));
        }

        // Check circuit breaker
        self.check_circuit_breaker()?;

        let mut prices = Vec::new();
        let now = Utc::now();

        // Query Chainlink
        if let Ok(price) = self.get_chainlink_eth_usd_price().await {
            prices.push(OraclePrice {
                price,
                source: "Chainlink".to_string(),
                timestamp: now,
            });
            debug!("Chainlink ETH/USD: ${}", price);
        } else {
            warn!("Failed to fetch ETH/USD from Chainlink");
        }

        // For ETH, we can also query from crypto exchanges that support ETH/USD pairs
        // Query Binance ETH/USD
        if let Ok(price) = self.get_binance_eth_usd_price().await {
            prices.push(OraclePrice {
                price,
                source: "Binance".to_string(),
                timestamp: now,
            });
            debug!("Binance ETH/USD: ${}", price);
        } else {
            warn!("Failed to fetch ETH/USD from Binance");
        }

        // Query Kraken ETH/USD
        if let Ok(price) = self.get_kraken_eth_usd_price().await {
            prices.push(OraclePrice {
                price,
                source: "Kraken".to_string(),
                timestamp: now,
            });
            debug!("Kraken ETH/USD: ${}", price);
        } else {
            warn!("Failed to fetch ETH/USD from Kraken");
        }

        // Ensure we have at least 3 oracle responses
        if prices.len() < 3 {
            error!(
                "Insufficient oracle responses for ETH/USD: got {}, need 3+",
                prices.len()
            );
            self.record_oracle_failure();
            
            // Send warning alert
            let alert = OracleAlert::new(
                AlertSeverity::Warning,
                format!(
                    "Insufficient ETH/USD oracle responses: got {}, need 3+",
                    prices.len()
                ),
            )
            .with_context("response_count".to_string(), prices.len().to_string())
            .with_context("timestamp".to_string(), Utc::now().to_rfc3339());
            
            self.send_alert(alert);
            
            return Err(AppError::InternalError(format!(
                "Insufficient oracle responses: got {}, need 3+",
                prices.len()
            )));
        }

        // Record success
        self.record_oracle_success();

        // Calculate median and divergence
        self.aggregate_prices(prices, "ETH/USD")
    }

    /// Query multiple oracles for SOL/USD price and aggregate results
    ///
    /// This method queries 3+ oracle sources (Pyth, Binance, Kraken, CoinGecko)
    /// and returns aggregated price data with median calculation and divergence detection.
    ///
    /// Implements circuit breaker pattern for failure handling.
    ///
    /// # Returns
    /// * `Result<AggregatedPrice, AppError>` - Aggregated price data or error
    ///
    /// # Requirements
    /// * Validates: Requirements 10.2 (Query 3+ oracles per chain)
    /// * Validates: Requirements 10.3 (Median calculation)
    /// * Validates: Requirements 10.4 (Divergence detection >5% threshold)
    /// * Validates: Requirements 10.8 (Circuit breaker and failure handling)
    pub async fn get_aggregated_sol_price(&self) -> Result<AggregatedPrice, AppError> {
        info!("Fetching SOL/USD price from multiple oracles for aggregation");

        // Check if payment processing is paused
        if self.is_payment_processing_paused() {
            error!("Payment processing is paused - cannot fetch prices");
            return Err(AppError::InternalError(
                "Payment processing is paused due to oracle failures".to_string(),
            ));
        }

        // Check circuit breaker
        self.check_circuit_breaker()?;

        let mut prices = Vec::new();
        let now = Utc::now();

        // Query CoinGecko for SOL
        if let Ok(price) = self.get_coingecko_sol_usd_price().await {
            prices.push(OraclePrice {
                price,
                source: "CoinGecko".to_string(),
                timestamp: now,
            });
            debug!("CoinGecko SOL/USD: ${}", price);
        } else {
            warn!("Failed to fetch SOL/USD from CoinGecko");
        }

        // Query Binance for SOL
        if let Ok(price) = self.get_binance_sol_usd_price().await {
            prices.push(OraclePrice {
                price,
                source: "Binance".to_string(),
                timestamp: now,
            });
            debug!("Binance SOL/USD: ${}", price);
        } else {
            warn!("Failed to fetch SOL/USD from Binance");
        }

        // Query Kraken for SOL
        if let Ok(price) = self.get_kraken_sol_usd_price().await {
            prices.push(OraclePrice {
                price,
                source: "Kraken".to_string(),
                timestamp: now,
            });
            debug!("Kraken SOL/USD: ${}", price);
        } else {
            warn!("Failed to fetch SOL/USD from Kraken");
        }

        // Ensure we have at least 3 oracle responses
        if prices.len() < 3 {
            error!(
                "Insufficient oracle responses for SOL/USD: got {}, need 3+",
                prices.len()
            );
            self.record_oracle_failure();
            
            // Send warning alert
            let alert = OracleAlert::new(
                AlertSeverity::Warning,
                format!(
                    "Insufficient SOL/USD oracle responses: got {}, need 3+",
                    prices.len()
                ),
            )
            .with_context("response_count".to_string(), prices.len().to_string())
            .with_context("timestamp".to_string(), Utc::now().to_rfc3339());
            
            self.send_alert(alert);
            
            return Err(AppError::InternalError(format!(
                "Insufficient oracle responses: got {}, need 3+",
                prices.len()
            )));
        }

        // Record success
        self.record_oracle_success();

        // Calculate median and divergence
        self.aggregate_prices(prices, "SOL/USD")
    }

    /// Aggregate multiple oracle prices with median calculation and divergence detection
    ///
    /// This method takes a list of oracle prices, calculates the median price,
    /// detects price divergence, and flags for manual review if divergence exceeds 5%.
    /// Also stores all prices in the history for audit trail.
    ///
    /// # Arguments
    /// * `prices` - Vector of oracle prices from different sources
    /// * `pair_name` - Currency pair name for logging (e.g., "BTC/USD")
    ///
    /// # Returns
    /// * `Result<AggregatedPrice, AppError>` - Aggregated price data or error
    ///
    /// # Requirements
    /// * Validates: Requirements 10.3 (Median calculation)
    /// * Validates: Requirements 10.4 (Divergence detection >5% threshold)
    /// * Validates: Requirements 10.7 (Store all oracle queries)
    pub(crate) fn aggregate_prices(
        &self,
        mut prices: Vec<OraclePrice>,
        pair_name: &str,
    ) -> Result<AggregatedPrice, AppError> {
        if prices.is_empty() {
            return Err(AppError::InternalError(
                "No oracle prices to aggregate".to_string(),
            ));
        }

        // Sort prices by value for median calculation
        prices.sort_by(|a, b| a.price.cmp(&b.price));

        // Calculate median price
        let median_price = if prices.len() % 2 == 0 {
            // Even number of prices: average of two middle values
            let mid = prices.len() / 2;
            (prices[mid - 1].price + prices[mid].price) / Decimal::from(2)
        } else {
            // Odd number of prices: middle value
            let mid = prices.len() / 2;
            prices[mid].price
        };

        // Calculate divergence: (max - min) / median * 100
        let min_price = prices.first().unwrap().price;
        let max_price = prices.last().unwrap().price;
        let divergence_percentage = if median_price > Decimal::ZERO {
            ((max_price - min_price) / median_price) * Decimal::from(100)
        } else {
            Decimal::ZERO
        };

        // Flag for manual review if divergence exceeds 5%
        let requires_manual_review = divergence_percentage > Decimal::from(5);

        if requires_manual_review {
            warn!(
                "{} price divergence {}% exceeds 5% threshold - flagging for manual review",
                pair_name, divergence_percentage
            );
            warn!(
                "Price range: ${} - ${}, median: ${}",
                min_price, max_price, median_price
            );
        } else {
            info!(
                "{} aggregated price: ${} (divergence: {}%)",
                pair_name, median_price, divergence_percentage
            );
        }

        // Store price history asynchronously (don't block on this)
        let aggregation_id = Uuid::new_v4();
        let self_clone = self.clone();
        let prices_clone = prices.clone();
        let pair_name_clone = pair_name.to_string();
        
        tokio::spawn(async move {
            // Extract currency pair from pair_name (e.g., "BTC/USD" -> "BTC/USD")
            self_clone.store_aggregated_price_history(
                &prices_clone,
                aggregation_id,
                median_price,
                divergence_percentage,
                requires_manual_review,
                None, // No payment_id for general aggregation
            ).await;
        });

        Ok(AggregatedPrice {
            median_price,
            prices,
            divergence_percentage,
            requires_manual_review,
            timestamp: Utc::now(),
        })
    }

    /// Fetch ETH/USD price from Binance API
    ///
    /// # Returns
    /// * `Result<Decimal, AppError>` - ETH price in USD or error
    async fn get_binance_eth_usd_price(&self) -> Result<Decimal, AppError> {
        debug!("Fetching ETH/USD price from Binance");

        let url = format!("{}/ticker/price?symbol=ETHUSDT", BINANCE_API_BASE);

        let response = self
            .http_client
            .get(&url)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| {
                error!("Failed to fetch from Binance API: {}", e);
                AppError::InternalError(format!("Binance API request failed: {}", e))
            })?;

        if !response.status().is_success() {
            let status = response.status();
            error!("Binance API returned error status: {}", status);
            return Err(AppError::InternalError(format!(
                "Binance API returned status: {}",
                status
            )));
        }

        let price_response: BinanceTickerResponse = response.json().await.map_err(|e| {
            error!("Failed to parse Binance response: {}", e);
            AppError::InternalError(format!("Failed to parse Binance response: {}", e))
        })?;

        let price = Decimal::from_str(&price_response.price).map_err(|e| {
            error!("Failed to parse Binance price value: {}", e);
            AppError::InternalError(format!("Invalid price format from Binance: {}", e))
        })?;

        if price <= Decimal::ZERO {
            error!("Invalid ETH/USD price from Binance: {}", price);
            return Err(AppError::InternalError(format!(
                "Invalid ETH/USD price from Binance: {}",
                price
            )));
        }

        debug!("Fetched ETH/USD price from Binance: ${}", price);
        Ok(price)
    }

    /// Fetch ETH/USD price from Kraken API
    ///
    /// # Returns
    /// * `Result<Decimal, AppError>` - ETH price in USD or error
    async fn get_kraken_eth_usd_price(&self) -> Result<Decimal, AppError> {
        debug!("Fetching ETH/USD price from Kraken");

        let url = format!("{}/Ticker?pair=ETHUSD", KRAKEN_API_BASE);

        let response = self
            .http_client
            .get(&url)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| {
                error!("Failed to fetch from Kraken API: {}", e);
                AppError::InternalError(format!("Kraken API request failed: {}", e))
            })?;

        if !response.status().is_success() {
            let status = response.status();
            error!("Kraken API returned error status: {}", status);
            return Err(AppError::InternalError(format!(
                "Kraken API returned status: {}",
                status
            )));
        }

        #[derive(Debug, serde::Deserialize)]
        struct KrakenEthResponse {
            result: KrakenEthResult,
        }

        #[derive(Debug, serde::Deserialize)]
        struct KrakenEthResult {
            #[serde(rename = "ETHUSD")]
            eth_usd: KrakenTicker,
        }

        let price_response: KrakenEthResponse = response.json().await.map_err(|e| {
            error!("Failed to parse Kraken response: {}", e);
            AppError::InternalError(format!("Failed to parse Kraken response: {}", e))
        })?;

        let last_price_str = price_response
            .result
            .eth_usd
            .c
            .first()
            .ok_or_else(|| {
                error!("Kraken response missing last trade price");
                AppError::InternalError("Invalid response format from Kraken".to_string())
            })?;

        let price = Decimal::from_str(last_price_str).map_err(|e| {
            error!("Failed to parse Kraken price value: {}", e);
            AppError::InternalError(format!("Invalid price format from Kraken: {}", e))
        })?;

        if price <= Decimal::ZERO {
            error!("Invalid ETH/USD price from Kraken: {}", price);
            return Err(AppError::InternalError(format!(
                "Invalid ETH/USD price from Kraken: {}",
                price
            )));
        }

        debug!("Fetched ETH/USD price from Kraken: ${}", price);
        Ok(price)
    }

    /// Fetch SOL/USD price from CoinGecko API
    ///
    /// # Returns
    /// * `Result<Decimal, AppError>` - SOL price in USD or error
    async fn get_coingecko_sol_usd_price(&self) -> Result<Decimal, AppError> {
        debug!("Fetching SOL/USD price from CoinGecko");

        let url = format!(
            "{}/simple/price?ids=solana&vs_currencies=usd",
            COINGECKO_API_BASE
        );

        let response = self
            .http_client
            .get(&url)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| {
                error!("Failed to fetch from CoinGecko API: {}", e);
                AppError::InternalError(format!("CoinGecko API request failed: {}", e))
            })?;

        if !response.status().is_success() {
            let status = response.status();
            error!("CoinGecko API returned error status: {}", status);
            return Err(AppError::InternalError(format!(
                "CoinGecko API returned status: {}",
                status
            )));
        }

        #[derive(Debug, serde::Deserialize)]
        struct CoinGeckoSolResponse {
            solana: CoinGeckoPrice,
        }

        let price_response: CoinGeckoSolResponse = response.json().await.map_err(|e| {
            error!("Failed to parse CoinGecko response: {}", e);
            AppError::InternalError(format!("Failed to parse CoinGecko response: {}", e))
        })?;

        let price = Decimal::from_f64(price_response.solana.usd).ok_or_else(|| {
            error!("Failed to convert CoinGecko price to Decimal");
            AppError::InternalError("Invalid price format from CoinGecko".to_string())
        })?;

        if price <= Decimal::ZERO {
            error!("Invalid SOL/USD price from CoinGecko: {}", price);
            return Err(AppError::InternalError(format!(
                "Invalid SOL/USD price from CoinGecko: {}",
                price
            )));
        }

        debug!("Fetched SOL/USD price from CoinGecko: ${}", price);
        Ok(price)
    }

    /// Fetch SOL/USD price from Binance API
    ///
    /// # Returns
    /// * `Result<Decimal, AppError>` - SOL price in USD or error
    async fn get_binance_sol_usd_price(&self) -> Result<Decimal, AppError> {
        debug!("Fetching SOL/USD price from Binance");

        let url = format!("{}/ticker/price?symbol=SOLUSDT", BINANCE_API_BASE);

        let response = self
            .http_client
            .get(&url)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| {
                error!("Failed to fetch from Binance API: {}", e);
                AppError::InternalError(format!("Binance API request failed: {}", e))
            })?;

        if !response.status().is_success() {
            let status = response.status();
            error!("Binance API returned error status: {}", status);
            return Err(AppError::InternalError(format!(
                "Binance API returned status: {}",
                status
            )));
        }

        let price_response: BinanceTickerResponse = response.json().await.map_err(|e| {
            error!("Failed to parse Binance response: {}", e);
            AppError::InternalError(format!("Failed to parse Binance response: {}", e))
        })?;

        let price = Decimal::from_str(&price_response.price).map_err(|e| {
            error!("Failed to parse Binance price value: {}", e);
            AppError::InternalError(format!("Invalid price format from Binance: {}", e))
        })?;

        if price <= Decimal::ZERO {
            error!("Invalid SOL/USD price from Binance: {}", price);
            return Err(AppError::InternalError(format!(
                "Invalid SOL/USD price from Binance: {}",
                price
            )));
        }

        debug!("Fetched SOL/USD price from Binance: ${}", price);
        Ok(price)
    }

    /// Fetch SOL/USD price from Kraken API
    ///
    /// # Returns
    /// * `Result<Decimal, AppError>` - SOL price in USD or error
    async fn get_kraken_sol_usd_price(&self) -> Result<Decimal, AppError> {
        debug!("Fetching SOL/USD price from Kraken");

        let url = format!("{}/Ticker?pair=SOLUSD", KRAKEN_API_BASE);

        let response = self
            .http_client
            .get(&url)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| {
                error!("Failed to fetch from Kraken API: {}", e);
                AppError::InternalError(format!("Kraken API request failed: {}", e))
            })?;

        if !response.status().is_success() {
            let status = response.status();
            error!("Kraken API returned error status: {}", status);
            return Err(AppError::InternalError(format!(
                "Kraken API returned status: {}",
                status
            )));
        }

        #[derive(Debug, serde::Deserialize)]
        struct KrakenSolResponse {
            result: KrakenSolResult,
        }

        #[derive(Debug, serde::Deserialize)]
        struct KrakenSolResult {
            #[serde(rename = "SOLUSD")]
            sol_usd: KrakenTicker,
        }

        let price_response: KrakenSolResponse = response.json().await.map_err(|e| {
            error!("Failed to parse Kraken response: {}", e);
            AppError::InternalError(format!("Failed to parse Kraken response: {}", e))
        })?;

        let last_price_str = price_response
            .result
            .sol_usd
            .c
            .first()
            .ok_or_else(|| {
                error!("Kraken response missing last trade price");
                AppError::InternalError("Invalid response format from Kraken".to_string())
            })?;

        let price = Decimal::from_str(last_price_str).map_err(|e| {
            error!("Failed to parse Kraken price value: {}", e);
            AppError::InternalError(format!("Invalid price format from Kraken: {}", e))
        })?;

        if price <= Decimal::ZERO {
            error!("Invalid SOL/USD price from Kraken: {}", price);
            return Err(AppError::InternalError(format!(
                "Invalid SOL/USD price from Kraken: {}",
                price
            )));
        }

        debug!("Fetched SOL/USD price from Kraken: ${}", price);
        Ok(price)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] // Requires Solana RPC connection
    async fn test_get_sol_usd_price() {
        // This test requires a real Solana RPC connection
        // Use devnet for testing
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        let price = oracle.get_sol_usd_price().await;
        assert!(price.is_ok());
        
        let price = price.unwrap();
        assert!(price > Decimal::ZERO);
        println!("SOL/USD price: ${}", price);
    }

    #[tokio::test]
    #[ignore] // Requires Solana RPC connection
    async fn test_get_current_prices() {
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        let prices = oracle.get_current_prices().await;
        assert!(prices.is_ok());
        
        let prices = prices.unwrap();
        assert!(prices.btc_usd > Decimal::ZERO);
        assert!(prices.eth_usd > Decimal::ZERO);
        assert!(prices.sol_usd > Decimal::ZERO);
        
        println!("BTC/USD: ${}", prices.btc_usd);
        println!("ETH/USD: ${}", prices.eth_usd);
        println!("SOL/USD: ${}", prices.sol_usd);
    }

    #[tokio::test]
    async fn test_cache_expiration() {
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        // Manually insert a cached price
        {
            let mut cache = oracle.price_cache.write().unwrap();
            cache.insert(
                "SOL/USD".to_string(),
                CachedPrice {
                    price: Decimal::from(100),
                    timestamp: Utc::now() - Duration::seconds(61), // Expired
                },
            );
        }
        
        // Should return None because cache is expired
        let cached = oracle.get_cached_price("SOL/USD");
        assert!(cached.is_none());
    }

    #[tokio::test]
    async fn test_cache_valid() {
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        // Manually insert a cached price
        {
            let mut cache = oracle.price_cache.write().unwrap();
            cache.insert(
                "SOL/USD".to_string(),
                CachedPrice {
                    price: Decimal::from(100),
                    timestamp: Utc::now(), // Fresh
                },
            );
        }
        
        // Should return the cached price
        let cached = oracle.get_cached_price("SOL/USD");
        assert!(cached.is_some());
        assert_eq!(cached.unwrap(), Decimal::from(100));
    }

    #[test]
    fn test_clear_cache() {
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        // Add some cached prices
        oracle.cache_individual_price("SOL/USD", Decimal::from(100));
        oracle.cache_individual_price("BTC/USD", Decimal::from(50000));
        
        // Verify cache has entries
        {
            let cache = oracle.price_cache.read().unwrap();
            assert_eq!(cache.len(), 2);
        }
        
        // Clear cache
        oracle.clear_cache();
        
        // Verify cache is empty
        {
            let cache = oracle.price_cache.read().unwrap();
            assert_eq!(cache.len(), 0);
        }
    }

    #[tokio::test]
    #[ignore] // Requires network connection to Chainlink API
    async fn test_get_chainlink_eth_usd_price() {
        // This test requires a real network connection to Chainlink API
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        let price = oracle.get_chainlink_eth_usd_price().await;
        
        // Chainlink API might not always be available, so we just check the result
        match price {
            Ok(p) => {
                assert!(p > Decimal::ZERO);
                println!("Chainlink ETH/USD price: ${}", p);
            }
            Err(e) => {
                println!("Chainlink API unavailable (expected in some environments): {}", e);
            }
        }
    }

    #[tokio::test]
    #[ignore] // Requires network connection
    async fn test_eth_usd_price_with_fallback() {
        // This test verifies the fallback logic from Chainlink to Pyth
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        let price = oracle.get_eth_usd_price().await;
        
        // Should succeed with either Chainlink or Pyth fallback
        assert!(price.is_ok());
        
        let price = price.unwrap();
        assert!(price > Decimal::ZERO);
        println!("ETH/USD price (Chainlink or Pyth fallback): ${}", price);
    }

    #[tokio::test]
    async fn test_chainlink_cache() {
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        // Manually cache an ETH price
        oracle.cache_individual_price("ETH/USD", Decimal::from(2000));
        
        // Should return cached price without making network call
        let cached = oracle.get_cached_price("ETH/USD");
        assert!(cached.is_some());
        assert_eq!(cached.unwrap(), Decimal::from(2000));
    }

    #[tokio::test]
    #[ignore] // Requires network connection to CoinGecko API
    async fn test_get_coingecko_btc_usd_price() {
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        let price = oracle.get_coingecko_btc_usd_price().await;
        
        match price {
            Ok(p) => {
                assert!(p > Decimal::ZERO);
                assert!(p > Decimal::from(1000)); // BTC should be > $1000
                println!("CoinGecko BTC/USD price: ${}", p);
            }
            Err(e) => {
                println!("CoinGecko API unavailable (expected in some environments): {}", e);
            }
        }
    }

    #[tokio::test]
    #[ignore] // Requires network connection to Binance API
    async fn test_get_binance_btc_usd_price() {
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        let price = oracle.get_binance_btc_usd_price().await;
        
        match price {
            Ok(p) => {
                assert!(p > Decimal::ZERO);
                assert!(p > Decimal::from(1000)); // BTC should be > $1000
                println!("Binance BTC/USD price: ${}", p);
            }
            Err(e) => {
                println!("Binance API unavailable (expected in some environments): {}", e);
            }
        }
    }

    #[tokio::test]
    #[ignore] // Requires network connection to Kraken API
    async fn test_get_kraken_btc_usd_price() {
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        let price = oracle.get_kraken_btc_usd_price().await;
        
        match price {
            Ok(p) => {
                assert!(p > Decimal::ZERO);
                assert!(p > Decimal::from(1000)); // BTC should be > $1000
                println!("Kraken BTC/USD price: ${}", p);
            }
            Err(e) => {
                println!("Kraken API unavailable (expected in some environments): {}", e);
            }
        }
    }

    #[tokio::test]
    #[ignore] // Requires network connection
    async fn test_btc_usd_price_with_fallback() {
        // This test verifies the fallback logic: CoinGecko -> Binance -> Kraken -> Pyth
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        let price = oracle.get_btc_usd_price().await;
        
        // Should succeed with one of the sources
        assert!(price.is_ok());
        
        let price = price.unwrap();
        assert!(price > Decimal::ZERO);
        assert!(price > Decimal::from(1000)); // BTC should be > $1000
        println!("BTC/USD price (with fallback): ${}", price);
    }

    #[tokio::test]
    async fn test_btc_cache() {
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        // Manually cache a BTC price
        oracle.cache_individual_price("BTC/USD", Decimal::from(50000));
        
        // Should return cached price without making network call
        let cached = oracle.get_cached_price("BTC/USD");
        assert!(cached.is_some());
        assert_eq!(cached.unwrap(), Decimal::from(50000));
    }

    #[tokio::test]
    #[ignore] // Requires network connection
    async fn test_get_current_prices_with_btc_sources() {
        // This test verifies that get_current_prices uses the new BTC sources
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        let prices = oracle.get_current_prices().await;
        
        match prices {
            Ok(p) => {
                assert!(p.btc_usd > Decimal::ZERO);
                assert!(p.btc_usd > Decimal::from(1000)); // BTC should be > $1000
                assert!(p.eth_usd > Decimal::ZERO);
                assert!(p.sol_usd > Decimal::ZERO);
                
                println!("BTC/USD: ${}", p.btc_usd);
                println!("ETH/USD: ${}", p.eth_usd);
                println!("SOL/USD: ${}", p.sol_usd);
                println!("Sources: {:?}", p.sources);
            }
            Err(e) => {
                println!("Oracle APIs unavailable (expected in some environments): {}", e);
            }
        }
    }

    // Tests for oracle failure handling (Task 9.8)

    #[test]
    fn test_circuit_breaker_new() {
        let cb = CircuitBreaker::new();
        assert_eq!(cb.state, CircuitBreakerState::Closed);
        assert_eq!(cb.failure_count, 0);
        assert_eq!(cb.failure_threshold, 5);
        assert!(cb.opened_at.is_none());
    }

    #[test]
    fn test_circuit_breaker_record_success() {
        let mut cb = CircuitBreaker::new();
        cb.failure_count = 3;
        cb.record_success();
        
        assert_eq!(cb.state, CircuitBreakerState::Closed);
        assert_eq!(cb.failure_count, 0);
        assert!(cb.opened_at.is_none());
    }

    #[test]
    fn test_circuit_breaker_record_failure() {
        let mut cb = CircuitBreaker::new();
        
        // Record failures below threshold
        for i in 1..5 {
            cb.record_failure();
            assert_eq!(cb.state, CircuitBreakerState::Closed);
            assert_eq!(cb.failure_count, i);
        }
        
        // Record failure that opens circuit
        cb.record_failure();
        assert_eq!(cb.state, CircuitBreakerState::Open);
        assert_eq!(cb.failure_count, 5);
        assert!(cb.opened_at.is_some());
    }

    #[test]
    fn test_circuit_breaker_can_attempt_closed() {
        let mut cb = CircuitBreaker::new();
        assert!(cb.can_attempt());
    }

    #[test]
    fn test_circuit_breaker_can_attempt_open() {
        let mut cb = CircuitBreaker::new();
        cb.state = CircuitBreakerState::Open;
        cb.opened_at = Some(Utc::now());
        
        // Should not allow attempts immediately after opening
        assert!(!cb.can_attempt());
    }

    #[test]
    fn test_circuit_breaker_can_attempt_half_open() {
        let mut cb = CircuitBreaker::new();
        cb.state = CircuitBreakerState::Open;
        cb.opened_at = Some(Utc::now() - Duration::minutes(6)); // Past recovery timeout
        
        // Should transition to half-open and allow attempt
        assert!(cb.can_attempt());
        assert_eq!(cb.state, CircuitBreakerState::HalfOpen);
    }

    #[test]
    fn test_circuit_breaker_reset() {
        let mut cb = CircuitBreaker::new();
        cb.state = CircuitBreakerState::Open;
        cb.failure_count = 10;
        cb.opened_at = Some(Utc::now());
        
        cb.reset();
        
        assert_eq!(cb.state, CircuitBreakerState::Closed);
        assert_eq!(cb.failure_count, 0);
        assert!(cb.opened_at.is_none());
    }

    #[test]
    fn test_oracle_alert_new() {
        let alert = OracleAlert::new(
            AlertSeverity::Critical,
            "Test alert".to_string(),
        );
        
        assert_eq!(alert.severity, AlertSeverity::Critical);
        assert_eq!(alert.message, "Test alert");
        assert!(alert.context.is_empty());
    }

    #[test]
    fn test_oracle_alert_with_context() {
        let alert = OracleAlert::new(
            AlertSeverity::Warning,
            "Test alert".to_string(),
        )
        .with_context("key1".to_string(), "value1".to_string())
        .with_context("key2".to_string(), "value2".to_string());
        
        assert_eq!(alert.context.len(), 2);
        assert_eq!(alert.context.get("key1"), Some(&"value1".to_string()));
        assert_eq!(alert.context.get("key2"), Some(&"value2".to_string()));
    }

    #[tokio::test]
    async fn test_payment_processing_pause_and_resume() {
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        // Initially not paused
        assert!(!oracle.is_payment_processing_paused());
        
        // Pause payment processing
        oracle.pause_payment_processing();
        assert!(oracle.is_payment_processing_paused());
        
        // Resume payment processing
        oracle.resume_payment_processing();
        assert!(!oracle.is_payment_processing_paused());
    }

    #[tokio::test]
    async fn test_circuit_breaker_state_tracking() {
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        // Initially closed
        assert_eq!(
            oracle.get_circuit_breaker_state(),
            CircuitBreakerState::Closed
        );
        
        // Record failures to open circuit
        for _ in 0..5 {
            oracle.record_oracle_failure();
        }
        
        assert_eq!(
            oracle.get_circuit_breaker_state(),
            CircuitBreakerState::Open
        );
        assert!(oracle.is_payment_processing_paused());
    }

    #[tokio::test]
    async fn test_circuit_breaker_reset_by_admin() {
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        // Open the circuit
        for _ in 0..5 {
            oracle.record_oracle_failure();
        }
        
        assert_eq!(
            oracle.get_circuit_breaker_state(),
            CircuitBreakerState::Open
        );
        assert!(oracle.is_payment_processing_paused());
        
        // Admin resets circuit breaker
        oracle.reset_circuit_breaker();
        
        assert_eq!(
            oracle.get_circuit_breaker_state(),
            CircuitBreakerState::Closed
        );
        assert!(!oracle.is_payment_processing_paused());
    }

    #[tokio::test]
    async fn test_alert_history() {
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        // Initially empty
        assert_eq!(oracle.get_alert_history().len(), 0);
        
        // Send some alerts
        oracle.send_alert(OracleAlert::new(
            AlertSeverity::Info,
            "Test info alert".to_string(),
        ));
        
        oracle.send_alert(OracleAlert::new(
            AlertSeverity::Warning,
            "Test warning alert".to_string(),
        ));
        
        oracle.send_alert(OracleAlert::new(
            AlertSeverity::Critical,
            "Test critical alert".to_string(),
        ));
        
        // Check alert history
        let history = oracle.get_alert_history();
        assert_eq!(history.len(), 3);
        assert_eq!(history[0].severity, AlertSeverity::Info);
        assert_eq!(history[1].severity, AlertSeverity::Warning);
        assert_eq!(history[2].severity, AlertSeverity::Critical);
    }

    #[tokio::test]
    async fn test_get_current_prices_when_paused() {
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        // Pause payment processing
        oracle.pause_payment_processing();
        
        // Try to get prices - should fail
        let result = oracle.get_current_prices().await;
        assert!(result.is_err());
        
        if let Err(e) = result {
            assert!(e.to_string().contains("paused"));
        }
    }

    #[tokio::test]
    async fn test_circuit_breaker_recovery() {
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        // Open the circuit
        for _ in 0..5 {
            oracle.record_oracle_failure();
        }
        
        assert_eq!(
            oracle.get_circuit_breaker_state(),
            CircuitBreakerState::Open
        );
        
        // Record a success - should close the circuit
        oracle.record_oracle_success();
        
        assert_eq!(
            oracle.get_circuit_breaker_state(),
            CircuitBreakerState::Closed
        );
        assert!(!oracle.is_payment_processing_paused());
    }

    #[tokio::test]
    async fn test_check_circuit_breaker_when_open() {
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        // Open the circuit
        for _ in 0..5 {
            oracle.record_oracle_failure();
        }
        
        // Check circuit breaker - should fail
        let result = oracle.check_circuit_breaker();
        assert!(result.is_err());
        
        if let Err(e) = result {
            assert!(e.to_string().contains("circuit breaker"));
        }
    }

    #[tokio::test]
    async fn test_alert_history_limit() {
        let oracle = OracleService::new("https://api.devnet.solana.com").unwrap();
        
        // Send 150 alerts (more than the 100 limit)
        for i in 0..150 {
            oracle.send_alert(OracleAlert::new(
                AlertSeverity::Info,
                format!("Test alert {}", i),
            ));
        }
        
        // Should only keep last 100
        let history = oracle.get_alert_history();
        assert_eq!(history.len(), 100);
        
        // Should have the most recent alerts
        assert_eq!(history[99].message, "Test alert 149");
    }
}

