use serde::Deserialize;
use std::env;
use solana_sdk::signature::Keypair;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub rabbitmq: RabbitMQConfig,
    pub blockchain: BlockchainConfig,
    pub solana: SolanaConfig,
    pub edgar: EdgarConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RabbitMQConfig {
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BlockchainConfig {
    pub solana_rpc_url: String,
    pub solana_network: String,
    pub ethereum_rpc_url: String,
    pub ethereum_network: String,
    pub bitcoin_rpc_url: String,
    pub bitcoin_network: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SolanaConfig {
    pub rpc_url: String,
    pub network: String,
    pub governance_program_id: String,
    pub ownership_program_id: String,
    pub escrow_program_id: String,
    pub payer_keypair_path: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EdgarConfig {
    pub api_key: String,
    pub cik: String,
    pub base_url: Option<String>,
}

impl SolanaConfig {
    /// Load the payer keypair from the configured path
    pub fn payer_keypair(&self) -> Keypair {
        // In production, this would load from a secure key management system
        // For now, we'll generate a new keypair or load from file
        if self.payer_keypair_path.is_empty() {
            // Generate a new keypair for testing
            Keypair::new()
        } else {
            // Load from file
            let keypair_bytes = std::fs::read(&self.payer_keypair_path)
                .expect("Failed to read payer keypair file");
            Keypair::from_bytes(&keypair_bytes)
                .expect("Failed to parse payer keypair")
        }
    }
}

impl Config {
    pub fn from_env() -> Result<Self, config::ConfigError> {
        Ok(Config {
            server: ServerConfig {
                host: env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
                port: env::var("SERVER_PORT")
                    .unwrap_or_else(|_| "8080".to_string())
                    .parse()
                    .unwrap_or(8080),
            },
            database: DatabaseConfig {
                url: env::var("DATABASE_URL")
                    .expect("DATABASE_URL must be set"),
                max_connections: env::var("DATABASE_MAX_CONNECTIONS")
                    .unwrap_or_else(|_| "10".to_string())
                    .parse()
                    .unwrap_or(10),
            },
            rabbitmq: RabbitMQConfig {
                url: env::var("RABBITMQ_URL")
                    .unwrap_or_else(|_| "amqp://localhost:5672".to_string()),
            },
            blockchain: BlockchainConfig {
                solana_rpc_url: env::var("SOLANA_RPC_URL")
                    .unwrap_or_else(|_| "https://api.devnet.solana.com".to_string()),
                solana_network: env::var("SOLANA_NETWORK")
                    .unwrap_or_else(|_| "devnet".to_string()),
                ethereum_rpc_url: env::var("ETHEREUM_RPC_URL")
                    .unwrap_or_else(|_| "https://eth-sepolia.g.alchemy.com/v2/demo".to_string()),
                ethereum_network: env::var("ETHEREUM_NETWORK")
                    .unwrap_or_else(|_| "sepolia".to_string()),
                bitcoin_rpc_url: env::var("BITCOIN_RPC_URL")
                    .unwrap_or_else(|_| "http://localhost:18332".to_string()),
                bitcoin_network: env::var("BITCOIN_NETWORK")
                    .unwrap_or_else(|_| "testnet".to_string()),
            },
            solana: SolanaConfig {
                rpc_url: env::var("SOLANA_RPC_URL")
                    .unwrap_or_else(|_| "https://api.devnet.solana.com".to_string()),
                network: env::var("SOLANA_NETWORK")
                    .unwrap_or_else(|_| "devnet".to_string()),
                governance_program_id: env::var("GOVERNANCE_PROGRAM_ID")
                    .unwrap_or_else(|_| "3yXKvPMKZmYKVWjKdW8qU3qU8zU8zU8zU8zU8zU8zU8z".to_string()),
                ownership_program_id: env::var("OWNERSHIP_PROGRAM_ID")
                    .unwrap_or_else(|_| "4yXKvPMKZmYKVWjKdW8qU3qU8zU8zU8zU8zU8zU8zU8z".to_string()),
                escrow_program_id: env::var("ESCROW_PROGRAM_ID")
                    .unwrap_or_else(|_| "5yXKvPMKZmYKVWjKdW8qU3qU8zU8zU8zU8zU8zU8zU8z".to_string()),
                payer_keypair_path: env::var("PAYER_KEYPAIR_PATH")
                    .unwrap_or_else(|_| "".to_string()),
            },
            edgar: EdgarConfig {
                api_key: env::var("SEC_EDGAR_API_KEY")
                    .unwrap_or_else(|_| "".to_string()),
                cik: env::var("SEC_EDGAR_CIK")
                    .unwrap_or_else(|_| "".to_string()),
                base_url: env::var("SEC_EDGAR_BASE_URL").ok(),
            },
        })
    }
}
