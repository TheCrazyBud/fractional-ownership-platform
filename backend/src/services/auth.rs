use crate::error::AppError;
use crate::models::auth::{Claims, LoginRequest, LoginResponse, RefreshTokenRequest};
use crate::repositories::user::UserRepository;
use chrono::{Duration, Utc};
use ed25519_dalek::{PublicKey, Signature, Verifier, PUBLIC_KEY_LENGTH, SIGNATURE_LENGTH};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use uuid::Uuid;

/// JWT secret key environment variable
const JWT_SECRET_ENV: &str = "JWT_SECRET";

/// Access token expiration time (15 minutes)
const ACCESS_TOKEN_EXPIRATION_MINUTES: i64 = 15;

/// Refresh token expiration time (7 days)
const REFRESH_TOKEN_EXPIRATION_DAYS: i64 = 7;

/// Maximum signature timestamp age (5 minutes)
const MAX_SIGNATURE_AGE_SECONDS: i64 = 5 * 60;

/// Authentication service for handling JWT tokens
#[derive(Clone)]
pub struct AuthService {
    user_repo: UserRepository,
    jwt_secret: String,
}

impl AuthService {
    /// Create a new authentication service
    pub fn new(user_repo: UserRepository) -> Result<Self, AppError> {
        let jwt_secret = std::env::var(JWT_SECRET_ENV).map_err(|_| {
            AppError::InternalError(format!("{} environment variable not set", JWT_SECRET_ENV))
        })?;

        Ok(Self {
            user_repo,
            jwt_secret,
        })
    }

    /// Login user with wallet signature
    /// 
    /// This function:
    /// 1. Finds user by email or wallet address
    /// 2. Verifies the wallet signature
    /// 3. Checks signature timestamp to prevent replay attacks
    /// 4. Generates JWT access and refresh tokens
    pub async fn login(&self, request: LoginRequest) -> Result<LoginResponse, AppError> {
        // Check signature timestamp to prevent replay attacks
        let now = Utc::now().timestamp();
        let signature_age = now - request.timestamp;
        
        if signature_age > MAX_SIGNATURE_AGE_SECONDS {
            return Err(AppError::Unauthorized(
                "Signature timestamp is too old".to_string(),
            ));
        }
        
        if signature_age < -MAX_SIGNATURE_AGE_SECONDS {
            return Err(AppError::Unauthorized(
                "Signature timestamp is in the future".to_string(),
            ));
        }

        // Find user by email or wallet address
        let user = if request.identifier.contains('@') {
            self.user_repo
                .find_by_email(&request.identifier)
                .await?
                .ok_or_else(|| AppError::NotFound("User not found".to_string()))?
        } else {
            // Find by wallet address
            let wallet = self
                .user_repo
                .find_wallet_address(&request.identifier, "SOLANA")
                .await?
                .ok_or_else(|| AppError::NotFound("Wallet address not found".to_string()))?;

            self.user_repo
                .find_by_id(wallet.user_id)
                .await?
                .ok_or_else(|| AppError::NotFound("User not found".to_string()))?
        };

        // Get user's primary wallet address
        let wallet_addresses = self.user_repo.get_wallet_addresses(user.id).await?;
        let primary_wallet = wallet_addresses
            .iter()
            .find(|w| w.chain == "SOLANA" && w.verified)
            .ok_or_else(|| AppError::NotFound("No verified Solana wallet found".to_string()))?;

        // Verify wallet signature
        self.verify_login_signature(
            &primary_wallet.address,
            &request.signature,
            request.timestamp,
        )?;

        // Generate tokens
        let access_token = self.generate_access_token(
            user.id,
            &user.email,
            &primary_wallet.address,
        )?;

        let refresh_token = self.generate_refresh_token(
            user.id,
            &user.email,
            &primary_wallet.address,
        )?;

        // Update last login time
        self.user_repo.update_last_login(user.id).await?;

        Ok(LoginResponse {
            access_token,
            refresh_token,
            token_type: "Bearer".to_string(),
            expires_in: ACCESS_TOKEN_EXPIRATION_MINUTES * 60,
        })
    }

    /// Refresh access token using refresh token
    pub async fn refresh_token(
        &self,
        request: RefreshTokenRequest,
    ) -> Result<LoginResponse, AppError> {
        // Decode refresh token
        let token_data = decode::<Claims>(
            &request.refresh_token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|e| AppError::Unauthorized(format!("Invalid refresh token: {}", e)))?;

        let user_id = Uuid::parse_str(&token_data.claims.sub)
            .map_err(|e| AppError::Unauthorized(format!("Invalid user ID in token: {}", e)))?;

        // Verify user still exists
        let user = self.user_repo
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        // Generate new access token
        let access_token = self.generate_access_token(
            user_id,
            &token_data.claims.email,
            &token_data.claims.wallet_address,
        )?;

        // Generate new refresh token
        let new_refresh_token = self.generate_refresh_token(
            user_id,
            &token_data.claims.email,
            &token_data.claims.wallet_address,
        )?;

        Ok(LoginResponse {
            access_token,
            refresh_token: new_refresh_token,
            token_type: "Bearer".to_string(),
            expires_in: ACCESS_TOKEN_EXPIRATION_MINUTES * 60,
        })
    }

    /// Logout user (no-op without Redis)
    pub async fn logout(&self, _user_id: Uuid) -> Result<(), AppError> {
        // Without Redis, logout is handled client-side by discarding tokens
        Ok(())
    }

    /// Verify JWT token and return claims
    pub fn verify_token(&self, token: &str) -> Result<Claims, AppError> {
        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|e| AppError::Unauthorized(format!("Invalid token: {}", e)))?;

        Ok(token_data.claims)
    }

    /// Generate JWT access token
    fn generate_access_token(
        &self,
        user_id: Uuid,
        email: &str,
        wallet_address: &str,
    ) -> Result<String, AppError> {
        let now = Utc::now();
        let expiration = now + Duration::minutes(ACCESS_TOKEN_EXPIRATION_MINUTES);

        let claims = Claims {
            sub: user_id.to_string(),
            email: email.to_string(),
            wallet_address: wallet_address.to_string(),
            iat: now.timestamp(),
            exp: expiration.timestamp(),
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::InternalError(format!("Failed to generate token: {}", e)))
    }

    /// Generate JWT refresh token
    fn generate_refresh_token(
        &self,
        user_id: Uuid,
        email: &str,
        wallet_address: &str,
    ) -> Result<String, AppError> {
        let now = Utc::now();
        let expiration = now + Duration::days(REFRESH_TOKEN_EXPIRATION_DAYS);

        let claims = Claims {
            sub: user_id.to_string(),
            email: email.to_string(),
            wallet_address: wallet_address.to_string(),
            iat: now.timestamp(),
            exp: expiration.timestamp(),
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::InternalError(format!("Failed to generate refresh token: {}", e)))
    }

    /// Create a simple JWT token for wallet address (for testing/development)
    /// In production, this should verify the signature first
    pub fn create_wallet_token(&self, wallet_address: &str) -> Result<String, AppError> {
        let now = Utc::now();
        let expiration = now + Duration::minutes(ACCESS_TOKEN_EXPIRATION_MINUTES);

        // Create a dummy user ID for the wallet
        let user_id = Uuid::new_v4();

        let claims = Claims {
            sub: user_id.to_string(),
            email: format!("{}@wallet.local", wallet_address),
            wallet_address: wallet_address.to_string(),
            iat: now.timestamp(),
            exp: expiration.timestamp(),
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::InternalError(format!("Failed to generate wallet token: {}", e)))
    }

    /// Verify Solana wallet signature for login
    /// 
    /// The signature should be created by signing the message:
    /// "Login at timestamp: {timestamp}"
    fn verify_login_signature(
        &self,
        wallet_address: &str,
        signature_base58: &str,
        timestamp: i64,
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
        let message = format!("Login at timestamp: {}", timestamp);

        // Verify the signature
        public_key
            .verify(message.as_bytes(), &signature)
            .map_err(|e| {
                AppError::Unauthorized(format!("Signature verification failed: {}", e))
            })?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_signature_age_validation() {
        let now = Utc::now().timestamp();
        
        // Valid timestamp (within 5 minutes)
        let valid_timestamp = now - 60; // 1 minute ago
        let age = now - valid_timestamp;
        assert!(age <= MAX_SIGNATURE_AGE_SECONDS);
        
        // Too old timestamp
        let old_timestamp = now - (6 * 60); // 6 minutes ago
        let age = now - old_timestamp;
        assert!(age > MAX_SIGNATURE_AGE_SECONDS);
        
        // Future timestamp
        let future_timestamp = now + (6 * 60); // 6 minutes in future
        let age = now - future_timestamp;
        assert!(age < -MAX_SIGNATURE_AGE_SECONDS);
    }
}

#[cfg(test)]
#[path = "auth_test.rs"]
mod auth_test;
