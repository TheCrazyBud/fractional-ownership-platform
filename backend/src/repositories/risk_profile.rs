use crate::error::AppError;
use crate::models::risk_profile::*;
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct RiskProfileRepository {
    pool: PgPool,
}

impl RiskProfileRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    // User Risk Profile Operations

    pub async fn create_risk_profile(
        &self,
        create: CreateRiskProfile,
    ) -> Result<UserRiskProfile, AppError> {
        let profile = sqlx::query_as::<_, UserRiskProfile>(
            r#"
            INSERT INTO user_risk_profiles (user_id, risk_score, risk_level)
            VALUES ($1, $2, $3)
            RETURNING *
            "#,
        )
        .bind(create.user_id)
        .bind(create.risk_score)
        .bind(create.risk_level.to_string())
        .fetch_one(&self.pool)
        .await?;

        Ok(profile)
    }

    pub async fn get_by_user_id(&self, user_id: Uuid) -> Result<Option<UserRiskProfile>, AppError> {
        let profile = sqlx::query_as::<_, UserRiskProfile>(
            r#"
            SELECT * FROM user_risk_profiles
            WHERE user_id = $1
            "#,
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(profile)
    }

    pub async fn update_risk_profile(
        &self,
        user_id: Uuid,
        update: UpdateRiskProfile,
    ) -> Result<UserRiskProfile, AppError> {
        let mut query = String::from("UPDATE user_risk_profiles SET updated_at = NOW()");
        let mut param_count = 1;

        if update.risk_score.is_some() {
            query.push_str(&format!(", risk_score = ${}", param_count));
            param_count += 1;
        }

        if update.risk_level.is_some() {
            query.push_str(&format!(", risk_level = ${}", param_count));
            param_count += 1;
        }

        if update.account_age_days.is_some() {
            query.push_str(&format!(", account_age_days = ${}", param_count));
            param_count += 1;
        }

        if update.login_frequency.is_some() {
            query.push_str(&format!(", login_frequency = ${}", param_count));
            param_count += 1;
        }

        if update.device_consistency_score.is_some() {
            query.push_str(&format!(", device_consistency_score = ${}", param_count));
            param_count += 1;
        }

        if update.location_consistency_score.is_some() {
            query.push_str(&format!(", location_consistency_score = ${}", param_count));
            param_count += 1;
        }

        if update.transaction_velocity.is_some() {
            query.push_str(&format!(", transaction_velocity = ${}", param_count));
            param_count += 1;
        }

        if update.dispute_count.is_some() {
            query.push_str(&format!(", dispute_count = ${}", param_count));
            param_count += 1;
        }

        if update.fraud_flags.is_some() {
            query.push_str(&format!(", fraud_flags = ${}", param_count));
            param_count += 1;
        }

        query.push_str(&format!(", last_calculated_at = NOW() WHERE user_id = ${} RETURNING *", param_count));

        let mut query_builder = sqlx::query_as::<_, UserRiskProfile>(&query).bind(user_id);

        if let Some(risk_score) = update.risk_score {
            query_builder = query_builder.bind(risk_score);
        }
        if let Some(risk_level) = update.risk_level {
            query_builder = query_builder.bind(risk_level.to_string());
        }
        if let Some(account_age_days) = update.account_age_days {
            query_builder = query_builder.bind(account_age_days);
        }
        if let Some(login_frequency) = update.login_frequency {
            query_builder = query_builder.bind(login_frequency);
        }
        if let Some(device_consistency_score) = update.device_consistency_score {
            query_builder = query_builder.bind(device_consistency_score);
        }
        if let Some(location_consistency_score) = update.location_consistency_score {
            query_builder = query_builder.bind(location_consistency_score);
        }
        if let Some(transaction_velocity) = update.transaction_velocity {
            query_builder = query_builder.bind(transaction_velocity);
        }
        if let Some(dispute_count) = update.dispute_count {
            query_builder = query_builder.bind(dispute_count);
        }
        if let Some(fraud_flags) = update.fraud_flags {
            query_builder = query_builder.bind(fraud_flags);
        }

        let profile = query_builder.fetch_one(&self.pool).await?;

        Ok(profile)
    }

    pub async fn get_high_risk_users(&self, limit: i64) -> Result<Vec<UserRiskProfile>, AppError> {
        let profiles = sqlx::query_as::<_, UserRiskProfile>(
            r#"
            SELECT * FROM user_risk_profiles
            WHERE risk_level IN ('HIGH', 'CRITICAL')
            ORDER BY risk_score DESC
            LIMIT $1
            "#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        Ok(profiles)
    }

    // Transaction Anomaly Operations

    pub async fn create_anomaly(
        &self,
        create: CreateAnomaly,
    ) -> Result<TransactionAnomaly, AppError> {
        let anomaly = sqlx::query_as::<_, TransactionAnomaly>(
            r#"
            INSERT INTO transaction_anomalies 
            (transaction_id, user_id, anomaly_type, confidence_score, details)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING *
            "#,
        )
        .bind(create.transaction_id)
        .bind(create.user_id)
        .bind(create.anomaly_type.to_string())
        .bind(create.confidence_score)
        .bind(create.details)
        .fetch_one(&self.pool)
        .await?;

        Ok(anomaly)
    }

    pub async fn get_anomaly(&self, id: Uuid) -> Result<Option<TransactionAnomaly>, AppError> {
        let anomaly = sqlx::query_as::<_, TransactionAnomaly>(
            r#"
            SELECT * FROM transaction_anomalies
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(anomaly)
    }

    pub async fn get_user_anomalies(
        &self,
        user_id: Uuid,
        limit: i64,
    ) -> Result<Vec<TransactionAnomaly>, AppError> {
        let anomalies = sqlx::query_as::<_, TransactionAnomaly>(
            r#"
            SELECT * FROM transaction_anomalies
            WHERE user_id = $1
            ORDER BY created_at DESC
            LIMIT $2
            "#,
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        Ok(anomalies)
    }

    pub async fn get_pending_anomalies(&self, limit: i64) -> Result<Vec<TransactionAnomaly>, AppError> {
        let anomalies = sqlx::query_as::<_, TransactionAnomaly>(
            r#"
            SELECT * FROM transaction_anomalies
            WHERE status = 'PENDING'
            ORDER BY confidence_score DESC, created_at ASC
            LIMIT $1
            "#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        Ok(anomalies)
    }

    pub async fn update_anomaly_status(
        &self,
        id: Uuid,
        status: AnomalyStatus,
        action_taken: Option<String>,
        reviewed_by: Option<Uuid>,
    ) -> Result<TransactionAnomaly, AppError> {
        let anomaly = sqlx::query_as::<_, TransactionAnomaly>(
            r#"
            UPDATE transaction_anomalies
            SET status = $1, action_taken = $2, reviewed_by = $3, reviewed_at = NOW()
            WHERE id = $4
            RETURNING *
            "#,
        )
        .bind(status.to_string())
        .bind(action_taken)
        .bind(reviewed_by)
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(anomaly)
    }

    // Device Fingerprint Operations

    pub async fn create_device_fingerprint(
        &self,
        create: CreateDeviceFingerprint,
    ) -> Result<DeviceFingerprint, AppError> {
        let fingerprint = sqlx::query_as::<_, DeviceFingerprint>(
            r#"
            INSERT INTO device_fingerprints 
            (user_id, fingerprint_hash, device_type, browser, os)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING *
            "#,
        )
        .bind(create.user_id)
        .bind(create.fingerprint_hash)
        .bind(create.device_type)
        .bind(create.browser)
        .bind(create.os)
        .fetch_one(&self.pool)
        .await?;

        Ok(fingerprint)
    }

    pub async fn get_device_fingerprint(
        &self,
        fingerprint_hash: &str,
    ) -> Result<Option<DeviceFingerprint>, AppError> {
        let fingerprint = sqlx::query_as::<_, DeviceFingerprint>(
            r#"
            SELECT * FROM device_fingerprints
            WHERE fingerprint_hash = $1
            "#,
        )
        .bind(fingerprint_hash)
        .fetch_optional(&self.pool)
        .await?;

        Ok(fingerprint)
    }

    pub async fn get_user_devices(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<DeviceFingerprint>, AppError> {
        let devices = sqlx::query_as::<_, DeviceFingerprint>(
            r#"
            SELECT * FROM device_fingerprints
            WHERE user_id = $1
            ORDER BY last_seen_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(devices)
    }

    pub async fn update_device_last_seen(
        &self,
        fingerprint_hash: &str,
    ) -> Result<DeviceFingerprint, AppError> {
        let device = sqlx::query_as::<_, DeviceFingerprint>(
            r#"
            UPDATE device_fingerprints
            SET last_seen_at = NOW()
            WHERE fingerprint_hash = $1
            RETURNING *
            "#,
        )
        .bind(fingerprint_hash)
        .fetch_one(&self.pool)
        .await?;

        Ok(device)
    }

    pub async fn mark_device_trusted(
        &self,
        fingerprint_hash: &str,
        is_trusted: bool,
    ) -> Result<DeviceFingerprint, AppError> {
        let device = sqlx::query_as::<_, DeviceFingerprint>(
            r#"
            UPDATE device_fingerprints
            SET is_trusted = $1
            WHERE fingerprint_hash = $2
            RETURNING *
            "#,
        )
        .bind(is_trusted)
        .bind(fingerprint_hash)
        .fetch_one(&self.pool)
        .await?;

        Ok(device)
    }

    // Whitelisted Wallet Operations

    pub async fn create_whitelisted_wallet(
        &self,
        create: CreateWhitelistedWallet,
    ) -> Result<WhitelistedWallet, AppError> {
        let wallet = sqlx::query_as::<_, WhitelistedWallet>(
            r#"
            INSERT INTO whitelisted_wallets 
            (user_id, wallet_address, chain, label)
            VALUES ($1, $2, $3, $4)
            RETURNING *
            "#,
        )
        .bind(create.user_id)
        .bind(create.wallet_address)
        .bind(create.chain)
        .bind(create.label)
        .fetch_one(&self.pool)
        .await?;

        Ok(wallet)
    }

    pub async fn get_whitelisted_wallet(
        &self,
        id: Uuid,
    ) -> Result<Option<WhitelistedWallet>, AppError> {
        let wallet = sqlx::query_as::<_, WhitelistedWallet>(
            r#"
            SELECT * FROM whitelisted_wallets
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(wallet)
    }

    pub async fn get_user_whitelisted_wallets(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<WhitelistedWallet>, AppError> {
        let wallets = sqlx::query_as::<_, WhitelistedWallet>(
            r#"
            SELECT * FROM whitelisted_wallets
            WHERE user_id = $1 AND status != 'REMOVED'
            ORDER BY added_at DESC
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(wallets)
    }

    pub async fn activate_whitelisted_wallet(
        &self,
        id: Uuid,
    ) -> Result<WhitelistedWallet, AppError> {
        let wallet = sqlx::query_as::<_, WhitelistedWallet>(
            r#"
            UPDATE whitelisted_wallets
            SET status = 'ACTIVE', activation_date = NOW()
            WHERE id = $1 AND status = 'PENDING'
            RETURNING *
            "#,
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(wallet)
    }

    pub async fn remove_whitelisted_wallet(
        &self,
        id: Uuid,
    ) -> Result<WhitelistedWallet, AppError> {
        let wallet = sqlx::query_as::<_, WhitelistedWallet>(
            r#"
            UPDATE whitelisted_wallets
            SET status = 'REMOVED', removed_at = NOW()
            WHERE id = $1
            RETURNING *
            "#,
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(wallet)
    }

    pub async fn get_pending_activations(&self) -> Result<Vec<WhitelistedWallet>, AppError> {
        let wallets = sqlx::query_as::<_, WhitelistedWallet>(
            r#"
            SELECT * FROM whitelisted_wallets
            WHERE status = 'PENDING' 
            AND added_at <= NOW() - INTERVAL '48 hours'
            ORDER BY added_at ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(wallets)
    }

    // Withdrawal Request Operations

    pub async fn create_withdrawal_request(
        &self,
        create: CreateWithdrawalRequest,
    ) -> Result<WithdrawalRequest, AppError> {
        let request = sqlx::query_as::<_, WithdrawalRequest>(
            r#"
            INSERT INTO withdrawal_requests 
            (user_id, amount, currency, destination_wallet, chain)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING *
            "#,
        )
        .bind(create.user_id)
        .bind(create.amount)
        .bind(create.currency)
        .bind(create.destination_wallet)
        .bind(create.chain)
        .fetch_one(&self.pool)
        .await?;

        Ok(request)
    }

    pub async fn get_withdrawal_request(
        &self,
        id: Uuid,
    ) -> Result<Option<WithdrawalRequest>, AppError> {
        let request = sqlx::query_as::<_, WithdrawalRequest>(
            r#"
            SELECT * FROM withdrawal_requests
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(request)
    }

    pub async fn get_user_withdrawal_requests(
        &self,
        user_id: Uuid,
        limit: i64,
    ) -> Result<Vec<WithdrawalRequest>, AppError> {
        let requests = sqlx::query_as::<_, WithdrawalRequest>(
            r#"
            SELECT * FROM withdrawal_requests
            WHERE user_id = $1
            ORDER BY created_at DESC
            LIMIT $2
            "#,
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        Ok(requests)
    }

    pub async fn update_withdrawal_status(
        &self,
        id: Uuid,
        status: WithdrawalStatus,
        cooling_until: Option<chrono::DateTime<Utc>>,
        rejection_reason: Option<String>,
    ) -> Result<WithdrawalRequest, AppError> {
        let request = sqlx::query_as::<_, WithdrawalRequest>(
            r#"
            UPDATE withdrawal_requests
            SET status = $1, cooling_until = $2, rejection_reason = $3
            WHERE id = $4
            RETURNING *
            "#,
        )
        .bind(status.to_string())
        .bind(cooling_until)
        .bind(rejection_reason)
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(request)
    }

    pub async fn complete_withdrawal(
        &self,
        id: Uuid,
        transaction_hash: String,
    ) -> Result<WithdrawalRequest, AppError> {
        let request = sqlx::query_as::<_, WithdrawalRequest>(
            r#"
            UPDATE withdrawal_requests
            SET status = 'COMPLETED', transaction_hash = $1, completed_at = NOW()
            WHERE id = $2
            RETURNING *
            "#,
        )
        .bind(transaction_hash)
        .bind(id)
        .fetch_one(&self.pool)
        .await?;

        Ok(request)
    }

    pub async fn get_cooling_withdrawals(&self) -> Result<Vec<WithdrawalRequest>, AppError> {
        let requests = sqlx::query_as::<_, WithdrawalRequest>(
            r#"
            SELECT * FROM withdrawal_requests
            WHERE status = 'COOLING' AND cooling_until <= NOW()
            ORDER BY cooling_until ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(requests)
    }
}
