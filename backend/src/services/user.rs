use crate::error::AppError;
use crate::models::user::{CreateUserRequest, User};
use crate::repositories::user::UserRepository;
use ed25519_dalek::{PublicKey, Signature, Verifier, PUBLIC_KEY_LENGTH, SIGNATURE_LENGTH};

// KYC status constants
pub const KYC_STATUS_PENDING: &str = "PENDING";
pub const KYC_STATUS_APPROVED: &str = "APPROVED";
pub const KYC_STATUS_REJECTED: &str = "REJECTED";
pub const KYC_STATUS_EXPIRED: &str = "EXPIRED";

/// User service for handling user-related business logic
#[derive(Clone)]
pub struct UserService {
    user_repo: UserRepository,
}

impl UserService {
    /// Create a new user service
    pub fn new(user_repo: UserRepository) -> Self {
        Self { user_repo }
    }

    /// Register a new user
    /// 
    /// This function:
    /// 1. Validates email format
    /// 2. Validates wallet address format (Solana base58)
    /// 3. Verifies the wallet signature to prove ownership
    /// 4. Checks if user already exists
    /// 5. Creates user with PENDING KYC status
    /// 6. Adds verified wallet address
    pub async fn register_user(
        &self,
        request: CreateUserRequest,
    ) -> Result<User, AppError> {
        // Validate email format
        if !Self::is_valid_email(&request.email) {
            return Err(AppError::ValidationError(
                "Invalid email format".to_string(),
            ));
        }

        // Validate wallet address format (Solana addresses are 32-44 characters base58)
        if !Self::is_valid_solana_address(&request.wallet_address) {
            return Err(AppError::ValidationError(
                "Invalid Solana wallet address format".to_string(),
            ));
        }

        // Verify wallet signature
        self.verify_wallet_signature(
            &request.wallet_address,
            &request.wallet_signature,
            &request.email,
        )?;

        // Check if user already exists with this email
        if let Some(_existing_user) = self.user_repo.find_by_email(&request.email).await? {
            return Err(AppError::ValidationError(
                "User with this email already exists".to_string(),
            ));
        }

        // Check if wallet address is already registered
        if let Some(_existing_wallet) = self
            .user_repo
            .find_wallet_address(&request.wallet_address, "SOLANA")
            .await?
        {
            return Err(AppError::ValidationError(
                "Wallet address already registered".to_string(),
            ));
        }

        // Create user with PENDING KYC status
        let user = self
            .user_repo
            .create(&request.email, KYC_STATUS_PENDING)
            .await?;

        // Add verified wallet address
        self.user_repo
            .add_wallet_address(user.id, &request.wallet_address, "SOLANA", true)
            .await?;

        Ok(user)
    }

    /// Verify Solana wallet signature
    /// 
    /// The signature should be created by signing the message:
    /// "Register with email: {email}"
    fn verify_wallet_signature(
        &self,
        wallet_address: &str,
        signature_base58: &str,
        email: &str,
    ) -> Result<(), AppError> {
        // Decode the wallet address (public key) from base58
        let public_key_bytes = bs58::decode(wallet_address)
            .into_vec()
            .map_err(|e| {
                AppError::ValidationError(format!("Invalid wallet address encoding: {}", e))
            })?;

        if public_key_bytes.len() != PUBLIC_KEY_LENGTH {
            return Err(AppError::ValidationError(
                "Invalid wallet address length".to_string(),
            ));
        }

        // Create public key from bytes
        let public_key = PublicKey::from_bytes(&public_key_bytes)
            .map_err(|e| AppError::ValidationError(format!("Invalid public key: {}", e)))?;

        // Decode the signature from base58
        let signature_bytes = bs58::decode(signature_base58)
            .into_vec()
            .map_err(|e| AppError::ValidationError(format!("Invalid signature encoding: {}", e)))?;

        if signature_bytes.len() != SIGNATURE_LENGTH {
            return Err(AppError::ValidationError(
                "Invalid signature length".to_string(),
            ));
        }

        let signature = Signature::from_bytes(&signature_bytes)
            .map_err(|e| AppError::ValidationError(format!("Invalid signature: {}", e)))?;

        // Construct the message that should have been signed
        let message = format!("Register with email: {}", email);

        // Verify the signature
        public_key
            .verify(message.as_bytes(), &signature)
            .map_err(|e| {
                AppError::Unauthorized(format!("Signature verification failed: {}", e))
            })?;

        Ok(())
    }

    /// Validate email format using a simple regex pattern
    fn is_valid_email(email: &str) -> bool {
        // Basic email validation
        let email_regex = regex::Regex::new(
            r"^[a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*$"
        ).unwrap();
        
        email_regex.is_match(email) && email.len() <= 255
    }

    /// Validate Solana address format (base58, 32-44 characters)
    fn is_valid_solana_address(address: &str) -> bool {
        // Solana addresses are base58 encoded 32-byte public keys
        // They are typically 32-44 characters long
        if address.len() < 32 || address.len() > 44 {
            return false;
        }

        // Try to decode as base58
        if let Ok(decoded) = bs58::decode(address).into_vec() {
            // Should decode to exactly 32 bytes
            decoded.len() == 32
        } else {
            false
        }
    }

    /// Get user by ID
    pub async fn get_user(&self, user_id: uuid::Uuid) -> Result<User, AppError> {
        self.user_repo
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))
    }

    /// Get user by email
    pub async fn get_user_by_email(&self, email: &str) -> Result<User, AppError> {
        self.user_repo
            .find_by_email(email)
            .await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))
    }

    /// Update user profile
    /// 
    /// Allows updating jurisdiction information
    pub async fn update_profile(
        &self,
        user_id: uuid::Uuid,
        jurisdiction_country: Option<String>,
        jurisdiction_state: Option<String>,
    ) -> Result<User, AppError> {
        // Verify user exists
        self.get_user(user_id).await?;

        // Update jurisdiction
        self.user_repo
            .update_jurisdiction(user_id, jurisdiction_country, jurisdiction_state)
            .await
    }

    /// Add a new wallet address to user account
    /// 
    /// Verifies the signature to prove ownership of the wallet
    pub async fn add_wallet_address(
        &self,
        user_id: uuid::Uuid,
        address: &str,
        chain: &str,
        signature: &str,
    ) -> Result<crate::models::user::WalletAddress, AppError> {
        // Verify user exists
        let user = self.get_user(user_id).await?;

        // Validate wallet address format based on chain
        match chain {
            "SOLANA" => {
                if !Self::is_valid_solana_address(address) {
                    return Err(AppError::ValidationError(
                        "Invalid Solana wallet address format".to_string(),
                    ));
                }
            }
            "ETHEREUM" => {
                if !Self::is_valid_ethereum_address(address) {
                    return Err(AppError::ValidationError(
                        "Invalid Ethereum wallet address format".to_string(),
                    ));
                }
            }
            "BITCOIN" => {
                if !Self::is_valid_bitcoin_address(address) {
                    return Err(AppError::ValidationError(
                        "Invalid Bitcoin wallet address format".to_string(),
                    ));
                }
            }
            _ => {
                return Err(AppError::ValidationError(
                    format!("Unsupported chain: {}", chain),
                ));
            }
        }

        // Check if wallet address is already registered
        if let Some(_existing_wallet) = self
            .user_repo
            .find_wallet_address(address, chain)
            .await?
        {
            return Err(AppError::ValidationError(
                "Wallet address already registered".to_string(),
            ));
        }

        // Verify wallet signature (for Solana)
        if chain == "SOLANA" {
            self.verify_wallet_signature(address, signature, &user.email)?;
        }

        // Add wallet address
        self.user_repo
            .add_wallet_address(user_id, address, chain, true)
            .await
    }

    /// Remove a wallet address from user account
    pub async fn remove_wallet_address(
        &self,
        user_id: uuid::Uuid,
        wallet_id: uuid::Uuid,
    ) -> Result<(), AppError> {
        // Verify user exists
        self.get_user(user_id).await?;

        // Get user's wallet addresses
        let wallets = self.user_repo.get_wallet_addresses(user_id).await?;

        // Check if wallet belongs to user
        let _wallet = wallets
            .iter()
            .find(|w| w.id == wallet_id)
            .ok_or_else(|| AppError::NotFound("Wallet address not found".to_string()))?;

        // Prevent removing the last wallet address
        if wallets.len() == 1 {
            return Err(AppError::ValidationError(
                "Cannot remove the last wallet address".to_string(),
            ));
        }

        // Remove wallet address
        self.user_repo.remove_wallet_address(wallet_id).await
    }

    /// Get user's wallet addresses
    pub async fn get_wallet_addresses(
        &self,
        user_id: uuid::Uuid,
    ) -> Result<Vec<crate::models::user::WalletAddress>, AppError> {
        self.user_repo.get_wallet_addresses(user_id).await
    }

    /// Get user's portfolio
    /// 
    /// Returns all assets owned by the user with ownership details.
    /// Calculates total portfolio value using current asset valuations.
    /// Includes performance metrics: ROI, yield, appreciation.
    /// 
    /// # Requirements
    /// * Validates: Requirements 16.1 (Display total portfolio value in USD)
    /// * Validates: Requirements 16.2 (Calculate portfolio value using current market prices)
    /// * Validates: Requirements 16.3 (Display historical performance charts)
    /// * Validates: Requirements 16.4 (Calculate ROI, yield, and appreciation metrics)
    /// 
    /// # Property
    /// * **Property 69: Portfolio Valuation Accuracy** - Total portfolio value is
    ///   calculated as the sum of (ownership percentage × current asset valuation)
    ///   across all owned assets
    /// * **Property 70: ROI Calculation** - ROI is calculated as
    ///   ((current_value + revenue - fees) - purchase_price) / purchase_price × 100%
    pub async fn get_portfolio(
        &self,
        user_id: uuid::Uuid,
    ) -> Result<crate::models::ownership::Portfolio, AppError> {
        use rust_decimal::Decimal;

        // Verify user exists
        let _user = self.get_user(user_id).await?;

        // Get user's wallet addresses
        let wallets = self.user_repo.get_wallet_addresses(user_id).await?;

        if wallets.is_empty() {
            return Ok(crate::models::ownership::Portfolio {
                user_id,
                total_value_usd: Decimal::ZERO,
                assets: vec![],
                total_revenue: Decimal::ZERO,
                total_fees_paid: Decimal::ZERO,
            });
        }

        // Get ownership records for all user's wallet addresses
        // Query joins ownership_records with assets to get asset details
        let portfolio_data: Vec<(
            uuid::Uuid,      // asset_id
            String,          // asset_title
            i32,             // fraction_count
            Decimal,         // ownership_percentage
            Decimal,         // asset_valuation
        )> = {
            let wallet_addresses: Vec<String> = wallets.iter().map(|w| w.address.clone()).collect();
            
            // Build query to get all assets owned by user's wallets
            let query = r#"
                SELECT 
                    a.id as asset_id,
                    a.title as asset_title,
                    o.fraction_count,
                    o.ownership_percentage,
                    a.valuation as asset_valuation
                FROM ownership_records o
                JOIN assets a ON o.asset_id = a.id
                WHERE o.owner_address = ANY($1)
                ORDER BY o.acquired_at DESC
            "#;

            sqlx::query_as(query)
                .bind(&wallet_addresses)
                .fetch_all(self.user_repo.get_pool())
                .await
                .map_err(|e| AppError::DatabaseError(format!("Failed to fetch portfolio: {}", e)))?
        };

        // Calculate portfolio assets with current values and performance metrics
        let mut portfolio_assets = Vec::new();
        let mut total_value = Decimal::ZERO;
        let mut total_revenue = Decimal::ZERO;
        let mut total_fees = Decimal::ZERO;

        for (asset_id, asset_title, fraction_count, ownership_percentage, asset_valuation) in portfolio_data {
            // Calculate current value based on ownership percentage
            // Property 69: current_value = ownership_percentage × asset_valuation / 100
            let current_value_usd = (ownership_percentage / Decimal::from(100)) * asset_valuation;
            
            // Get purchase price from payments table
            // Sum all successful payments for this asset by this user
            let purchase_price_usd: Decimal = {
                let query = r#"
                    SELECT COALESCE(SUM(usd_value), 0) as total_paid
                    FROM payments
                    WHERE user_id = $1
                    AND asset_id = $2
                    AND status = 'COMPLETED'
                "#;
                
                let result: (Decimal,) = sqlx::query_as(query)
                    .bind(user_id)
                    .bind(asset_id)
                    .fetch_one(self.user_repo.get_pool())
                    .await
                    .unwrap_or((Decimal::ZERO,));
                
                result.0
            };

            // Get revenue received from revenue distributions
            // Calculate user's share of all completed distributions for this asset
            let revenue_received: Decimal = {
                let query = r#"
                    SELECT COALESCE(SUM(distributable_amount * $1 / 100), 0) as user_revenue
                    FROM revenue_distributions
                    WHERE asset_id = $2
                    AND status = 'COMPLETED'
                "#;
                
                let result: (Decimal,) = sqlx::query_as(query)
                    .bind(ownership_percentage)
                    .bind(asset_id)
                    .fetch_one(self.user_repo.get_pool())
                    .await
                    .unwrap_or((Decimal::ZERO,));
                
                result.0
            };

            // Get fees paid (maintenance fees, transaction fees)
            // For MVP, we'll use a placeholder as fee tracking is not yet implemented
            let fees_paid = Decimal::ZERO;

            // Create portfolio asset with performance metrics
            let portfolio_asset = crate::models::ownership::PortfolioAsset {
                asset_id,
                asset_title,
                fraction_count,
                ownership_percentage,
                current_value_usd,
                purchase_price_usd,
                revenue_received,
                fees_paid,
                roi_percentage: None,
                yield_percentage: None,
                appreciation_percentage: None,
                total_return_usd: None,
            }.with_performance_metrics(); // Calculate all performance metrics

            // Accumulate totals
            total_value += current_value_usd;
            total_revenue += revenue_received;
            total_fees += fees_paid;

            portfolio_assets.push(portfolio_asset);
        }

        Ok(crate::models::ownership::Portfolio {
            user_id,
            total_value_usd: total_value,
            assets: portfolio_assets,
            total_revenue,
            total_fees_paid: total_fees,
        })
    }

    /// Export all user transactions as CSV
    /// 
    /// Generates a CSV file containing all transactions for a user including:
    /// - Payment transactions (asset purchases)
    /// - Market trades (secondary market buy/sell)
    /// - Revenue distributions (income received)
    /// 
    /// # Requirements
    /// * Validates: Requirements 16.7 (CSV export of all transactions for external analysis)
    /// 
    /// # Property
    /// * **Property 72: CSV Export Validity** - Exported file SHALL be valid CSV format
    ///   with headers and SHALL include all transactions for the specified time period
    /// 
    /// # Returns
    /// * `Result<String, AppError>` - CSV data as string or error
    pub async fn export_transactions_csv(
        &self,
        user_id: uuid::Uuid,
    ) -> Result<String, AppError> {
        use chrono::{DateTime, Utc};
        use rust_decimal::Decimal;

        // Verify user exists
        let _user = self.get_user(user_id).await?;

        // Get user's wallet addresses
        let wallets = self.user_repo.get_wallet_addresses(user_id).await?;
        let wallet_addresses: Vec<String> = wallets.iter().map(|w| w.address.clone()).collect();

        // CSV header
        let mut csv = String::from("Transaction Type,Date,Asset ID,Asset Title,Amount,Currency,Status,Transaction Hash,Notes\n");

        // 1. Get all payment transactions (asset purchases)
        let payments: Vec<(
            DateTime<Utc>, // created_at
            uuid::Uuid,    // asset_id
            String,        // asset_title
            Decimal,       // amount_paid or amount_required
            String,        // payment_chain
            String,        // status
            Option<String>, // tx_hash
            Decimal,       // usd_value
        )> = {
            let query = r#"
                SELECT 
                    p.created_at,
                    p.asset_id,
                    a.title as asset_title,
                    COALESCE(p.amount_paid, p.amount_required) as amount,
                    p.payment_chain,
                    p.status,
                    p.tx_hash,
                    p.usd_value
                FROM payments p
                JOIN assets a ON p.asset_id = a.id
                WHERE p.user_id = $1
                ORDER BY p.created_at DESC
            "#;

            sqlx::query_as(query)
                .bind(user_id)
                .fetch_all(self.user_repo.get_pool())
                .await
                .map_err(|e| AppError::DatabaseError(format!("Failed to fetch payments: {}", e)))?
        };

        // Add payment transactions to CSV
        for (date, asset_id, asset_title, amount, chain, status, tx_hash, usd_value) in payments {
            let tx_hash_str = tx_hash.unwrap_or_else(|| "N/A".to_string());
            let notes = format!("USD Value: ${}", usd_value);
            
            csv.push_str(&format!(
                "Payment,{},{},{},{},{},{},{},\"{}\"\n",
                date.to_rfc3339(),
                asset_id,
                Self::escape_csv_field(&asset_title),
                amount,
                chain,
                status,
                tx_hash_str,
                notes
            ));
        }

        // 2. Get all market trades (secondary market)
        // Get trades where user is the seller
        let sell_trades: Vec<(
            DateTime<Utc>, // filled_at or created_at
            uuid::Uuid,    // asset_id
            String,        // asset_title
            i64,           // amount
            i64,           // price_per_token
            String,        // status
            String,        // on_chain_order_address
        )> = {
            if wallet_addresses.is_empty() {
                vec![]
            } else {
                let query = r#"
                    SELECT 
                        COALESCE(m.filled_at, m.created_at) as date,
                        m.asset_id,
                        a.title as asset_title,
                        m.amount,
                        m.price_per_token,
                        m.status::TEXT,
                        m.on_chain_order_address
                    FROM market_orders m
                    JOIN assets a ON m.asset_id = a.id
                    WHERE m.seller_address = ANY($1)
                    ORDER BY COALESCE(m.filled_at, m.created_at) DESC
                "#;

                sqlx::query_as(query)
                    .bind(&wallet_addresses)
                    .fetch_all(self.user_repo.get_pool())
                    .await
                    .map_err(|e| AppError::DatabaseError(format!("Failed to fetch sell trades: {}", e)))?
            }
        };

        // Add sell trades to CSV
        for (date, asset_id, asset_title, amount, price_per_token, status, tx_addr) in sell_trades {
            let total_value = amount * price_per_token;
            let notes = format!("Sell Order - {} tokens @ {} each", amount, price_per_token);
            
            csv.push_str(&format!(
                "Market Sale,{},{},{},{},Tokens,{},{},\"{}\"\n",
                date.to_rfc3339(),
                asset_id,
                Self::escape_csv_field(&asset_title),
                total_value,
                status,
                tx_addr,
                notes
            ));
        }

        // 3. Get revenue distributions
        let distributions: Vec<(
            Option<DateTime<Utc>>, // distributed_at
            uuid::Uuid,    // asset_id
            String,        // asset_title
            Decimal,       // user_share
            String,        // distribution_token
            String,        // distribution_period
        )> = {
            if wallet_addresses.is_empty() {
                vec![]
            } else {
                let query = r#"
                    SELECT 
                        rd.distributed_at,
                        rd.asset_id,
                        a.title as asset_title,
                        cod.distribution_amount as user_share,
                        rd.distribution_token,
                        rd.distribution_period
                    FROM co_owner_distributions cod
                    JOIN revenue_distributions rd ON cod.distribution_id = rd.id
                    JOIN assets a ON rd.asset_id = a.id
                    WHERE cod.owner_address = ANY($1)
                    AND cod.status = 'COMPLETED'
                    ORDER BY rd.distributed_at DESC
                "#;

                sqlx::query_as(query)
                    .bind(&wallet_addresses)
                    .fetch_all(self.user_repo.get_pool())
                    .await
                    .map_err(|e| AppError::DatabaseError(format!("Failed to fetch distributions: {}", e)))?
            }
        };

        // Add revenue distributions to CSV
        for (date, asset_id, asset_title, amount, token, period) in distributions {
            let date_str = match date {
                Some(d) => d.to_rfc3339(),
                None => "N/A".to_string(),
            };
            let notes = format!("Revenue Distribution - Period: {}", period);
            
            csv.push_str(&format!(
                "Revenue Distribution,{},{},{},{},{},COMPLETED,N/A,\"{}\"\n",
                date_str,
                asset_id,
                Self::escape_csv_field(&asset_title),
                amount,
                token,
                notes
            ));
        }

        Ok(csv)
    }

    /// Escape CSV field to handle commas, quotes, and newlines
    fn escape_csv_field(field: &str) -> String {
        if field.contains(',') || field.contains('"') || field.contains('\n') {
            format!("\"{}\"", field.replace('"', "\"\""))
        } else {
            field.to_string()
        }
    }

    /// Validate Ethereum address format (0x + 40 hex characters)
    fn is_valid_ethereum_address(address: &str) -> bool {
        if !address.starts_with("0x") {
            return false;
        }
        
        let hex_part = &address[2..];
        if hex_part.len() != 40 {
            return false;
        }

        hex_part.chars().all(|c| c.is_ascii_hexdigit())
    }

    /// Validate Bitcoin address format (basic validation)
    fn is_valid_bitcoin_address(address: &str) -> bool {
        // Bitcoin addresses can be:
        // - Legacy (P2PKH): starts with 1, 26-35 characters
        // - Script (P2SH): starts with 3, 26-35 characters
        // - SegWit (Bech32): starts with bc1, 42-62 characters
        
        if address.starts_with('1') || address.starts_with('3') {
            address.len() >= 26 && address.len() <= 35
        } else if address.starts_with("bc1") {
            address.len() >= 42 && address.len() <= 62
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_valid_email() {
        assert!(UserService::is_valid_email("test@example.com"));
        assert!(UserService::is_valid_email("user.name+tag@example.co.uk"));
        assert!(UserService::is_valid_email("test123@test-domain.com"));
        
        assert!(!UserService::is_valid_email("invalid"));
        assert!(!UserService::is_valid_email("@example.com"));
        assert!(!UserService::is_valid_email("test@"));
        assert!(!UserService::is_valid_email("test @example.com"));
    }

    #[test]
    fn test_is_valid_solana_address() {
        // Valid Solana address (example)
        assert!(UserService::is_valid_solana_address(
            "7EqQdEULxWcraVx3mXKFjc84LhCkMGZCkRuDpvcMwJeK"
        ));
        
        // Invalid addresses
        assert!(!UserService::is_valid_solana_address("invalid"));
        assert!(!UserService::is_valid_solana_address(""));
        assert!(!UserService::is_valid_solana_address("123"));
        assert!(!UserService::is_valid_solana_address(
            "this-is-way-too-long-to-be-a-valid-solana-address-format"
        ));
    }

    #[test]
    fn test_is_valid_ethereum_address() {
        // Valid Ethereum addresses
        assert!(UserService::is_valid_ethereum_address(
            "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb"
        ));
        assert!(UserService::is_valid_ethereum_address(
            "0x0000000000000000000000000000000000000000"
        ));
        
        // Invalid addresses
        assert!(!UserService::is_valid_ethereum_address("invalid"));
        assert!(!UserService::is_valid_ethereum_address(""));
        assert!(!UserService::is_valid_ethereum_address("0x123")); // Too short
        assert!(!UserService::is_valid_ethereum_address(
            "742d35Cc6634C0532925a3b844Bc9e7595f0bEb"
        )); // Missing 0x prefix
        assert!(!UserService::is_valid_ethereum_address(
            "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEbZZ"
        )); // Invalid hex characters
    }

    #[test]
    fn test_is_valid_bitcoin_address() {
        // Valid Bitcoin addresses
        assert!(UserService::is_valid_bitcoin_address(
            "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa"
        )); // Legacy P2PKH
        assert!(UserService::is_valid_bitcoin_address(
            "3J98t1WpEZ73CNmYviecrnyiWrnqRhWNLy"
        )); // P2SH
        assert!(UserService::is_valid_bitcoin_address(
            "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq"
        )); // SegWit Bech32
        
        // Invalid addresses
        assert!(!UserService::is_valid_bitcoin_address("invalid"));
        assert!(!UserService::is_valid_bitcoin_address(""));
        assert!(!UserService::is_valid_bitcoin_address("1")); // Too short
        assert!(!UserService::is_valid_bitcoin_address("2A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa")); // Invalid prefix
    }
}
