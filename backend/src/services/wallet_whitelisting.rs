use crate::error::AppError;
use crate::models::risk_profile::*;
use crate::repositories::risk_profile::RiskProfileRepository;
use crate::services::risk_scoring::RiskScoringService;
use chrono::{Duration, Utc, Local};
use uuid::Uuid;

pub struct WalletWhitelistingService {
    risk_repo: RiskProfileRepository,
    risk_scoring: RiskScoringService,
}

impl WalletWhitelistingService {
    pub fn new(
        risk_repo: RiskProfileRepository,
        risk_scoring: RiskScoringService,
    ) -> Self {
        Self {
            risk_repo,
            risk_scoring,
        }
    }

    /// Add a wallet to whitelist (48-hour activation period)
    pub async fn add_wallet(
        &self,
        user_id: Uuid,
        wallet_address: &str,
        chain: &str,
        label: Option<String>,
    ) -> Result<WhitelistedWallet, AppError> {
        // Validate wallet address format
        self.validate_wallet_address(wallet_address, chain)?;

        // Check if wallet already exists
        let existing = self.risk_repo.get_user_whitelisted_wallets(user_id).await?;
        
        if existing.iter().any(|w| w.wallet_address == wallet_address && w.chain == chain) {
            return Err(AppError::ValidationError(
                "Wallet already whitelisted".to_string()
            ));
        }

        // Check wallet limit
        let active_count = existing.iter()
            .filter(|w| w.status == WalletStatus::Active || w.status == WalletStatus::Pending)
            .count();

        if active_count >= 10 {
            return Err(AppError::ValidationError(
                "Maximum number of whitelisted wallets reached (10)".to_string()
            ));
        }

        // Create whitelisted wallet
        let create = CreateWhitelistedWallet {
            user_id,
            wallet_address: wallet_address.to_string(),
            chain: chain.to_string(),
            label,
        };

        let wallet = self.risk_repo.create_whitelisted_wallet(create).await?;

        // TODO: Send email/SMS notification about new wallet
        // self.send_wallet_notification(user_id, &wallet).await?;

        Ok(wallet)
    }

    /// Validate wallet address format
    fn validate_wallet_address(&self, address: &str, chain: &str) -> Result<(), AppError> {
        match chain {
            "BTC" | "BITCOIN" => {
                // Bitcoin addresses: 26-35 characters, alphanumeric
                if address.len() < 26 || address.len() > 35 {
                    return Err(AppError::ValidationError(
                        "Invalid Bitcoin address length".to_string()
                    ));
                }
            }
            "ETH" | "ETHEREUM" => {
                // Ethereum addresses: 42 characters, starts with 0x
                if !address.starts_with("0x") || address.len() != 42 {
                    return Err(AppError::ValidationError(
                        "Invalid Ethereum address format".to_string()
                    ));
                }
            }
            "SOL" | "SOLANA" => {
                // Solana addresses: 32-44 characters, base58
                if address.len() < 32 || address.len() > 44 {
                    return Err(AppError::ValidationError(
                        "Invalid Solana address length".to_string()
                    ));
                }
            }
            _ => {
                return Err(AppError::ValidationError(
                    format!("Unsupported chain: {}", chain)
                ));
            }
        }

        Ok(())
    }

    /// Get user's whitelisted wallets
    pub async fn get_user_wallets(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<WhitelistedWallet>, AppError> {
        self.risk_repo.get_user_whitelisted_wallets(user_id).await
    }

    /// Remove a wallet from whitelist
    pub async fn remove_wallet(
        &self,
        wallet_id: Uuid,
        user_id: Uuid,
    ) -> Result<WhitelistedWallet, AppError> {
        // Verify wallet belongs to user
        let wallet = self.risk_repo.get_whitelisted_wallet(wallet_id).await?
            .ok_or_else(|| AppError::NotFound("Wallet not found".to_string()))?;

        if wallet.user_id != user_id {
            return Err(AppError::Forbidden("Not authorized to remove this wallet".to_string()));
        }

        self.risk_repo.remove_whitelisted_wallet(wallet_id).await
    }

    /// Process pending wallet activations (background job)
    /// Activates wallets after 48-hour waiting period
    pub async fn process_pending_activations(&self) -> Result<usize, AppError> {
        let pending = self.risk_repo.get_pending_activations().await?;
        let mut activated = 0;

        for wallet in pending {
            // Verify 48 hours have passed
            let hours_since_added = (Local::now().naive_local() - wallet.added_at).num_hours();
            
            if hours_since_added >= 48 {
                match self.risk_repo.activate_whitelisted_wallet(wallet.id).await {
                    Ok(_) => {
                        activated += 1;
                        // TODO: Send activation notification
                        // self.send_activation_notification(wallet.user_id, &wallet).await?;
                    }
                    Err(e) => {
                        eprintln!("Error activating wallet {}: {:?}", wallet.id, e);
                    }
                }
            }
        }

        Ok(activated)
    }

    /// Get wallet activation status
    pub async fn get_wallet_status(
        &self,
        wallet_id: Uuid,
    ) -> Result<WalletActivationStatus, AppError> {
        let wallet = self.risk_repo.get_whitelisted_wallet(wallet_id).await?
            .ok_or_else(|| AppError::NotFound("Wallet not found".to_string()))?;

        let hours_since_added = (Local::now().naive_local() - wallet.added_at).num_hours();
        let hours_remaining = if wallet.status == WalletStatus::Pending {
            (48 - hours_since_added).max(0)
        } else {
            0
        };

        let activation_time = if wallet.status == WalletStatus::Pending {
            Some(wallet.added_at + Duration::hours(48))
        } else {
            wallet.activation_date
        };

        Ok(WalletActivationStatus {
            wallet_id: wallet.id,
            status: wallet.status,
            hours_remaining,
            activation_time,
            can_withdraw: wallet.status == WalletStatus::Active,
        })
    }

    /// Check if wallet is active and can be used for withdrawals
    pub async fn can_withdraw_to_wallet(
        &self,
        user_id: Uuid,
        wallet_address: &str,
        chain: &str,
    ) -> Result<bool, AppError> {
        let wallets = self.risk_repo.get_user_whitelisted_wallets(user_id).await?;

        let is_active = wallets.iter().any(|w| {
            w.wallet_address == wallet_address 
            && w.chain == chain 
            && w.status == WalletStatus::Active
        });

        Ok(is_active)
    }

    /// Get wallet statistics
    pub async fn get_wallet_statistics(
        &self,
        user_id: Uuid,
    ) -> Result<WalletStatistics, AppError> {
        let wallets = self.risk_repo.get_user_whitelisted_wallets(user_id).await?;

        let active_count = wallets.iter()
            .filter(|w| w.status == WalletStatus::Active)
            .count();

        let pending_count = wallets.iter()
            .filter(|w| w.status == WalletStatus::Pending)
            .count();

        let by_chain = self.count_by_chain(&wallets);

        Ok(WalletStatistics {
            total_wallets: wallets.len(),
            active_wallets: active_count,
            pending_wallets: pending_count,
            max_wallets: 10,
            remaining_slots: 10 - (active_count + pending_count),
            wallets_by_chain: by_chain,
        })
    }

    /// Count wallets by chain
    fn count_by_chain(&self, wallets: &[WhitelistedWallet]) -> std::collections::HashMap<String, usize> {
        let mut counts = std::collections::HashMap::new();

        for wallet in wallets {
            if wallet.status != WalletStatus::Removed {
                *counts.entry(wallet.chain.clone()).or_insert(0) += 1;
            }
        }

        counts
    }
}

/// Wallet activation status
#[derive(Debug, Clone, serde::Serialize)]
pub struct WalletActivationStatus {
    pub wallet_id: Uuid,
    pub status: WalletStatus,
    pub hours_remaining: i64,
    pub activation_time: Option<chrono::NaiveDateTime>,
    pub can_withdraw: bool,
}

/// Wallet statistics
#[derive(Debug, Clone, serde::Serialize)]
pub struct WalletStatistics {
    pub total_wallets: usize,
    pub active_wallets: usize,
    pub pending_wallets: usize,
    pub max_wallets: usize,
    pub remaining_slots: usize,
    pub wallets_by_chain: std::collections::HashMap<String, usize>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::user::UserRepository;
    use crate::repositories::payment::PaymentRepository;

    #[test]
    fn test_bitcoin_address_validation() {
        let pool = sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap();
        let service = WalletWhitelistingService {
            risk_repo: RiskProfileRepository::new(pool.clone()),
            risk_scoring: RiskScoringService::new(
                RiskProfileRepository::new(pool.clone()),
                UserRepository::new(pool.clone()),
                PaymentRepository::new(pool.clone()),
            ),
        };

        // Valid Bitcoin address
        assert!(service.validate_wallet_address("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa", "BTC").is_ok());
        
        // Too short
        assert!(service.validate_wallet_address("1A1zP1eP5QGefi2DM", "BTC").is_err());
        
        // Too long
        assert!(service.validate_wallet_address("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa1234567890", "BTC").is_err());
    }

    #[test]
    fn test_ethereum_address_validation() {
        let pool = sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap();
        let service = WalletWhitelistingService {
            risk_repo: RiskProfileRepository::new(pool.clone()),
            risk_scoring: RiskScoringService::new(
                RiskProfileRepository::new(pool.clone()),
                UserRepository::new(pool.clone()),
                PaymentRepository::new(pool.clone()),
            ),
        };

        // Valid Ethereum address
        assert!(service.validate_wallet_address("0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb", "ETH").is_ok());
        
        // Missing 0x prefix
        assert!(service.validate_wallet_address("742d35Cc6634C0532925a3b844Bc9e7595f0bEb", "ETH").is_err());
        
        // Wrong length
        assert!(service.validate_wallet_address("0x742d35Cc6634C0532925a3b844Bc9e7595f0b", "ETH").is_err());
    }

    #[test]
    fn test_unsupported_chain() {
        let pool = sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap();
        let service = WalletWhitelistingService {
            risk_repo: RiskProfileRepository::new(pool.clone()),
            risk_scoring: RiskScoringService::new(
                RiskProfileRepository::new(pool.clone()),
                UserRepository::new(pool.clone()),
                PaymentRepository::new(pool.clone()),
            ),
        };

        assert!(service.validate_wallet_address("some_address", "DOGE").is_err());
    }
}
