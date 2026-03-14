use crate::error::AppError;
use crate::models::risk_profile::*;
use crate::repositories::risk_profile::RiskProfileRepository;
use crate::repositories::payment::PaymentRepository;
use chrono::{Duration, Timelike, Utc};
use rust_decimal::Decimal;
use std::collections::HashMap;
use uuid::Uuid;

pub struct AnomalyDetectionService {
    risk_repo: RiskProfileRepository,
    payment_repo: PaymentRepository,
}

impl AnomalyDetectionService {
    pub fn new(
        risk_repo: RiskProfileRepository,
        payment_repo: PaymentRepository,
    ) -> Self {
        Self {
            risk_repo,
            payment_repo,
        }
    }

    /// Analyze a transaction for anomalies
    pub async fn analyze_transaction(
        &self,
        transaction_id: Uuid,
        user_id: Uuid,
        amount: Decimal,
        currency: &str,
        timestamp: chrono::DateTime<Utc>,
    ) -> Result<Vec<TransactionAnomaly>, AppError> {
        let mut anomalies = Vec::new();

        // Check for unusual amount
        if let Some(anomaly) = self.check_unusual_amount(user_id, amount, currency).await? {
            let create = CreateAnomaly {
                transaction_id,
                user_id,
                anomaly_type: AnomalyType::UnusualAmount,
                confidence_score: anomaly.confidence,
                details: anomaly.details,
            };
            let created = self.risk_repo.create_anomaly(create).await?;
            anomalies.push(created);
        }

        // Check for unusual time
        if let Some(anomaly) = self.check_unusual_time(user_id, timestamp).await? {
            let create = CreateAnomaly {
                transaction_id,
                user_id,
                anomaly_type: AnomalyType::UnusualTime,
                confidence_score: anomaly.confidence,
                details: anomaly.details,
            };
            let created = self.risk_repo.create_anomaly(create).await?;
            anomalies.push(created);
        }

        // Check for rapid transactions
        if let Some(anomaly) = self.check_rapid_transactions(user_id).await? {
            let create = CreateAnomaly {
                transaction_id,
                user_id,
                anomaly_type: AnomalyType::RapidTransactions,
                confidence_score: anomaly.confidence,
                details: anomaly.details,
            };
            let created = self.risk_repo.create_anomaly(create).await?;
            anomalies.push(created);
        }

        // Check for suspicious patterns
        if let Some(anomaly) = self.check_suspicious_pattern(user_id, amount).await? {
            let create = CreateAnomaly {
                transaction_id,
                user_id,
                anomaly_type: AnomalyType::SuspiciousPattern,
                confidence_score: anomaly.confidence,
                details: anomaly.details,
            };
            let created = self.risk_repo.create_anomaly(create).await?;
            anomalies.push(created);
        }

        Ok(anomalies)
    }

    /// Check if transaction amount is unusual for this user
    async fn check_unusual_amount(
        &self,
        user_id: Uuid,
        amount: Decimal,
        currency: &str,
    ) -> Result<Option<AnomalyDetection>, AppError> {
        // Get user's payment history
        let payments = self.payment_repo.get_by_user(user_id).await?;

        if payments.is_empty() {
            // First transaction - flag if very large
            if amount > Decimal::from(10000) {
                return Ok(Some(AnomalyDetection {
                    confidence: Decimal::from_str_exact("0.85").unwrap(),
                    details: serde_json::json!({
                        "reason": "First transaction with large amount",
                        "amount": amount.to_string(),
                        "currency": currency,
                        "threshold": "10000"
                    }),
                }));
            }
            return Ok(None);
        }

        // Calculate average and standard deviation
        let amounts: Vec<Decimal> = payments.iter()
            .filter_map(|p| p.amount_paid)
            .collect();

        let avg = self.calculate_average(&amounts);
        let std_dev = self.calculate_std_deviation(&amounts, avg);

        // Flag if amount is more than 3 standard deviations from average
        let z_score = if std_dev > Decimal::ZERO {
            (amount - avg) / std_dev
        } else {
            Decimal::ZERO
        };

        if z_score.abs() > Decimal::from(3) {
            return Ok(Some(AnomalyDetection {
                confidence: Decimal::from_str_exact("0.90").unwrap(),
                details: serde_json::json!({
                    "reason": "Amount significantly deviates from user's pattern",
                    "amount": amount.to_string(),
                    "average": avg.to_string(),
                    "std_deviation": std_dev.to_string(),
                    "z_score": z_score.to_string()
                }),
            }));
        }

        Ok(None)
    }

    /// Check if transaction time is unusual
    async fn check_unusual_time(
        &self,
        user_id: Uuid,
        timestamp: chrono::DateTime<Utc>,
    ) -> Result<Option<AnomalyDetection>, AppError> {
        let hour = timestamp.hour();

        // Flag transactions between 2 AM and 5 AM (unusual hours)
        if hour >= 2 && hour < 5 {
            return Ok(Some(AnomalyDetection {
                confidence: Decimal::from_str_exact("0.70").unwrap(),
                details: serde_json::json!({
                    "reason": "Transaction during unusual hours",
                    "hour": hour,
                    "timestamp": timestamp.to_rfc3339()
                }),
            }));
        }

        Ok(None)
    }

    /// Check for rapid succession of transactions
    async fn check_rapid_transactions(
        &self,
        user_id: Uuid,
    ) -> Result<Option<AnomalyDetection>, AppError> {
        let payments = self.payment_repo.get_by_user(user_id).await?;

        // Count transactions in last hour
        let one_hour_ago = Utc::now() - Duration::hours(1);
        let recent_count = payments.iter()
            .filter(|p| p.created_at > one_hour_ago)
            .count();

        // Flag if more than 5 transactions in an hour
        if recent_count > 5 {
            return Ok(Some(AnomalyDetection {
                confidence: Decimal::from_str_exact("0.85").unwrap(),
                details: serde_json::json!({
                    "reason": "Rapid succession of transactions",
                    "count_last_hour": recent_count,
                    "threshold": 5
                }),
            }));
        }

        Ok(None)
    }

    /// Check for suspicious transaction patterns
    async fn check_suspicious_pattern(
        &self,
        user_id: Uuid,
        amount: Decimal,
    ) -> Result<Option<AnomalyDetection>, AppError> {
        let payments = self.payment_repo.get_by_user(user_id).await?;

        // Check for round number pattern (potential structuring)
        if self.is_round_number(amount) {
            let recent_round = payments.iter()
                .filter(|p| {
                    let hours_ago = (Utc::now() - p.created_at).num_hours();
                    hours_ago <= 24 && p.amount_paid.map_or(false, |amt| self.is_round_number(amt))
                })
                .count();

            // Flag if multiple round number transactions in 24 hours
            if recent_round >= 3 {
                return Ok(Some(AnomalyDetection {
                    confidence: Decimal::from_str_exact("0.75").unwrap(),
                    details: serde_json::json!({
                        "reason": "Multiple round number transactions (potential structuring)",
                        "amount": amount.to_string(),
                        "count_24h": recent_round
                    }),
                }));
            }
        }

        Ok(None)
    }

    /// Check if amount is a round number
    fn is_round_number(&self, amount: Decimal) -> bool {
        let amount_f64 = amount.to_string().parse::<f64>().unwrap_or(0.0);
        amount_f64 % 1000.0 == 0.0 || amount_f64 % 500.0 == 0.0
    }

    /// Calculate average of decimal values
    fn calculate_average(&self, values: &[Decimal]) -> Decimal {
        if values.is_empty() {
            return Decimal::ZERO;
        }

        let sum: Decimal = values.iter().sum();
        sum / Decimal::from(values.len())
    }

    /// Calculate standard deviation
    fn calculate_std_deviation(&self, values: &[Decimal], mean: Decimal) -> Decimal {
        if values.len() <= 1 {
            return Decimal::ZERO;
        }

        let variance: Decimal = values.iter()
            .map(|v| {
                let diff = *v - mean;
                diff * diff
            })
            .sum::<Decimal>() / Decimal::from(values.len() - 1);

        // Approximate square root for Decimal
        let variance_f64 = variance.to_string().parse::<f64>().unwrap_or(0.0);
        Decimal::from_f64_retain(variance_f64.sqrt()).unwrap_or(Decimal::ZERO)
    }

    /// Get pending anomalies for admin review
    pub async fn get_pending_anomalies(&self, limit: i64) -> Result<Vec<TransactionAnomaly>, AppError> {
        self.risk_repo.get_pending_anomalies(limit).await
    }

    /// Review an anomaly
    pub async fn review_anomaly(
        &self,
        anomaly_id: Uuid,
        status: AnomalyStatus,
        action_taken: Option<String>,
        reviewed_by: Uuid,
    ) -> Result<TransactionAnomaly, AppError> {
        self.risk_repo.update_anomaly_status(
            anomaly_id,
            status,
            action_taken,
            Some(reviewed_by),
        ).await
    }

    /// Check if transaction should be blocked
    pub async fn should_block_transaction(
        &self,
        user_id: Uuid,
        anomalies: &[TransactionAnomaly],
    ) -> Result<bool, AppError> {
        // Block if any anomaly has confidence > 0.90
        let high_confidence = anomalies.iter()
            .any(|a| a.confidence_score > Decimal::from_str_exact("0.90").unwrap());

        if high_confidence {
            return Ok(true);
        }

        // Block if user has critical risk level
        if let Some(profile) = self.risk_repo.get_by_user_id(user_id).await? {
            if profile.risk_level == RiskLevel::Critical {
                return Ok(true);
            }
        }

        Ok(false)
    }

    /// Get user's anomaly history
    pub async fn get_user_anomalies(
        &self,
        user_id: Uuid,
        limit: i64,
    ) -> Result<Vec<TransactionAnomaly>, AppError> {
        self.risk_repo.get_user_anomalies(user_id, limit).await
    }
}

#[derive(Debug)]
struct AnomalyDetection {
    confidence: Decimal,
    details: serde_json::Value,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_round_number() {
        let service = AnomalyDetectionService {
            risk_repo: RiskProfileRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
            payment_repo: PaymentRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
        };

        assert!(service.is_round_number(Decimal::from(1000)));
        assert!(service.is_round_number(Decimal::from(5000)));
        assert!(service.is_round_number(Decimal::from(500)));
        assert!(!service.is_round_number(Decimal::from_str_exact("1234.56").unwrap()));
    }

    #[test]
    fn test_calculate_average() {
        let service = AnomalyDetectionService {
            risk_repo: RiskProfileRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
            payment_repo: PaymentRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
        };

        let values = vec![
            Decimal::from(100),
            Decimal::from(200),
            Decimal::from(300),
        ];

        let avg = service.calculate_average(&values);
        assert_eq!(avg, Decimal::from(200));
    }
}
