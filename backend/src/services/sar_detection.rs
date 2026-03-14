// SAR Detection Rules
// Implements detection rules for suspicious activity per AML requirements

use crate::error::AppError;
use crate::models::{
    ActivityType, CreateSuspiciousActivityRequest, SuspiciousActivityStatus, Transaction,
};
use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use std::str::FromStr;
use uuid::Uuid;

/// SAR detection rules implementation
pub struct SARDetectionRules;

impl SARDetectionRules {
    /// Check for large transaction rule (>$5,000)
    /// Requirement 9.1: Detect transactions over $5,000 with suspicious patterns
    pub fn check_large_transaction(
        transaction: &Transaction,
    ) -> Option<CreateSuspiciousActivityRequest> {
        let threshold = Decimal::from_str("5000.00").unwrap();

        if transaction.amount > threshold {
            // Calculate risk score based on amount
            let risk_score = Self::calculate_large_transaction_risk_score(&transaction.amount);

            Some(CreateSuspiciousActivityRequest {
                user_id: Some(transaction.user_id),
                activity_type: ActivityType::LargeTransaction.as_str().to_string(),
                detection_rule: "TRANSACTION_OVER_5000".to_string(),
                transaction_ids: vec![transaction.id],
                amount: Some(transaction.amount),
                description: format!(
                    "Large transaction detected: ${} on {}. Transaction type: {}",
                    transaction.amount,
                    transaction.timestamp.format("%Y-%m-%d %H:%M:%S"),
                    transaction.transaction_type
                ),
                risk_score,
            })
        } else {
            None
        }
    }

    /// Check for rapid movement of funds
    /// Requirement 9.2: Detect rapid movement of funds between accounts
    pub fn check_rapid_movement(
        user_transactions: &[Transaction],
    ) -> Option<CreateSuspiciousActivityRequest> {
        if user_transactions.len() < 3 {
            return None;
        }

        // Sort transactions by timestamp
        let mut sorted_txs = user_transactions.to_vec();
        sorted_txs.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

        // Check for 3+ transactions within 24 hours
        let time_window = Duration::hours(24);
        let mut rapid_groups: Vec<Vec<&Transaction>> = Vec::new();

        for i in 0..sorted_txs.len() {
            let mut group = vec![&sorted_txs[i]];
            let start_time = sorted_txs[i].timestamp;

            for j in (i + 1)..sorted_txs.len() {
                if sorted_txs[j].timestamp - start_time <= time_window {
                    group.push(&sorted_txs[j]);
                } else {
                    break;
                }
            }

            if group.len() >= 3 {
                rapid_groups.push(group);
                break; // Found suspicious pattern
            }
        }

        if let Some(group) = rapid_groups.first() {
            let total_amount: Decimal = group.iter().map(|tx| tx.amount).sum();
            let transaction_ids: Vec<Uuid> = group.iter().map(|tx| tx.id).collect();
            let user_id = group[0].user_id;

            let risk_score = Self::calculate_rapid_movement_risk_score(group.len(), &total_amount);

            Some(CreateSuspiciousActivityRequest {
                user_id: Some(user_id),
                activity_type: ActivityType::RapidMovement.as_str().to_string(),
                detection_rule: "RAPID_MOVEMENT_24H".to_string(),
                transaction_ids,
                amount: Some(total_amount),
                description: format!(
                    "Rapid movement detected: {} transactions totaling ${} within 24 hours",
                    group.len(),
                    total_amount
                ),
                risk_score,
            })
        } else {
            None
        }
    }

    /// Check for structuring patterns (multiple transactions just below threshold)
    /// Requirement 9.3: Detect structuring patterns
    pub fn check_structuring(
        user_transactions: &[Transaction],
    ) -> Option<CreateSuspiciousActivityRequest> {
        if user_transactions.len() < 2 {
            return None;
        }

        // Structuring threshold: $10,000 (CTR threshold)
        let ctr_threshold = Decimal::from_str("10000.00").unwrap();
        let structuring_threshold = Decimal::from_str("9000.00").unwrap(); // Just below CTR

        // Look for multiple transactions just below $10,000 within 7 days
        let time_window = Duration::days(7);
        let mut sorted_txs = user_transactions.to_vec();
        sorted_txs.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

        let mut suspicious_groups: Vec<Vec<&Transaction>> = Vec::new();

        for i in 0..sorted_txs.len() {
            let start_time = sorted_txs[i].timestamp;
            let mut group = Vec::new();

            for j in i..sorted_txs.len() {
                if sorted_txs[j].timestamp - start_time <= time_window {
                    // Check if transaction is just below CTR threshold
                    if sorted_txs[j].amount >= structuring_threshold
                        && sorted_txs[j].amount < ctr_threshold
                    {
                        group.push(&sorted_txs[j]);
                    }
                } else {
                    break;
                }
            }

            // If 2+ transactions just below threshold, flag as structuring
            if group.len() >= 2 {
                let total: Decimal = group.iter().map(|tx| tx.amount).sum();
                if total >= ctr_threshold {
                    suspicious_groups.push(group);
                    break;
                }
            }
        }

        if let Some(group) = suspicious_groups.first() {
            let total_amount: Decimal = group.iter().map(|tx| tx.amount).sum();
            let transaction_ids: Vec<Uuid> = group.iter().map(|tx| tx.id).collect();
            let user_id = group[0].user_id;

            let risk_score = Self::calculate_structuring_risk_score(group.len(), &total_amount);

            Some(CreateSuspiciousActivityRequest {
                user_id: Some(user_id),
                activity_type: ActivityType::Structuring.as_str().to_string(),
                detection_rule: "STRUCTURING_PATTERN".to_string(),
                transaction_ids,
                amount: Some(total_amount),
                description: format!(
                    "Structuring pattern detected: {} transactions totaling ${} within 7 days, each just below $10,000 CTR threshold",
                    group.len(),
                    total_amount
                ),
                risk_score,
            })
        } else {
            None
        }
    }

    /// Check for transactions involving sanctioned jurisdictions
    /// Requirement 9.4: Detect transactions involving sanctioned jurisdictions
    pub fn check_sanctioned_jurisdiction(
        transaction: &Transaction,
        sanctioned_countries: &[String],
    ) -> Option<CreateSuspiciousActivityRequest> {
        let is_sanctioned = transaction
            .source_jurisdiction
            .as_ref()
            .map(|j| sanctioned_countries.contains(j))
            .unwrap_or(false)
            || transaction
                .destination_jurisdiction
                .as_ref()
                .map(|j| sanctioned_countries.contains(j))
                .unwrap_or(false);

        if is_sanctioned {
            let sanctioned_jurisdiction = transaction
                .source_jurisdiction
                .as_ref()
                .or(transaction.destination_jurisdiction.as_ref())
                .unwrap();

            Some(CreateSuspiciousActivityRequest {
                user_id: Some(transaction.user_id),
                activity_type: ActivityType::SanctionedJurisdiction.as_str().to_string(),
                detection_rule: "SANCTIONED_JURISDICTION".to_string(),
                transaction_ids: vec![transaction.id],
                amount: Some(transaction.amount),
                description: format!(
                    "Transaction involving sanctioned jurisdiction: {}. Amount: ${}",
                    sanctioned_jurisdiction, transaction.amount
                ),
                risk_score: 95, // High risk score for sanctions violations
            })
        } else {
            None
        }
    }

    /// Apply all detection rules to a transaction
    pub fn apply_all_rules(
        transaction: &Transaction,
        user_recent_transactions: &[Transaction],
        sanctioned_countries: &[String],
    ) -> Vec<CreateSuspiciousActivityRequest> {
        let mut detections = Vec::new();

        // Check large transaction rule
        if let Some(detection) = Self::check_large_transaction(transaction) {
            detections.push(detection);
        }

        // Check rapid movement rule
        if let Some(detection) = Self::check_rapid_movement(user_recent_transactions) {
            detections.push(detection);
        }

        // Check structuring rule
        if let Some(detection) = Self::check_structuring(user_recent_transactions) {
            detections.push(detection);
        }

        // Check sanctioned jurisdiction rule
        if let Some(detection) =
            Self::check_sanctioned_jurisdiction(transaction, sanctioned_countries)
        {
            detections.push(detection);
        }

        detections
    }

    // Risk score calculation helpers

    fn calculate_large_transaction_risk_score(amount: &Decimal) -> i32 {
        let amount_f64 = amount.to_string().parse::<f64>().unwrap_or(0.0);

        if amount_f64 >= 100_000.0 {
            85
        } else if amount_f64 >= 50_000.0 {
            75
        } else if amount_f64 >= 25_000.0 {
            65
        } else if amount_f64 >= 10_000.0 {
            55
        } else {
            45
        }
    }

    fn calculate_rapid_movement_risk_score(transaction_count: usize, total_amount: &Decimal) -> i32 {
        let base_score = match transaction_count {
            3..=5 => 60,
            6..=10 => 70,
            _ => 80,
        };

        let amount_f64 = total_amount.to_string().parse::<f64>().unwrap_or(0.0);
        let amount_bonus = if amount_f64 >= 50_000.0 {
            15
        } else if amount_f64 >= 25_000.0 {
            10
        } else if amount_f64 >= 10_000.0 {
            5
        } else {
            0
        };

        (base_score + amount_bonus).min(100)
    }

    fn calculate_structuring_risk_score(transaction_count: usize, total_amount: &Decimal) -> i32 {
        // Structuring is high risk
        let base_score = 80;

        let count_bonus = match transaction_count {
            2..=3 => 0,
            4..=5 => 5,
            _ => 10,
        };

        let amount_f64 = total_amount.to_string().parse::<f64>().unwrap_or(0.0);
        let amount_bonus = if amount_f64 >= 50_000.0 {
            10
        } else if amount_f64 >= 25_000.0 {
            5
        } else {
            0
        };

        (base_score + count_bonus + amount_bonus).min(100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_transaction(amount: &str, timestamp: DateTime<Utc>) -> Transaction {
        Transaction {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            amount: Decimal::from_str(amount).unwrap(),
            timestamp,
            transaction_type: "INVESTMENT".to_string(),
            source_jurisdiction: Some("US".to_string()),
            destination_jurisdiction: None,
        }
    }

    #[test]
    fn test_large_transaction_detection() {
        let tx = create_test_transaction("6000.00", Utc::now());
        let result = SARDetectionRules::check_large_transaction(&tx);

        assert!(result.is_some());
        let detection = result.unwrap();
        assert_eq!(detection.activity_type, "LARGE_TRANSACTION");
        assert_eq!(detection.detection_rule, "TRANSACTION_OVER_5000");
        assert!(detection.risk_score > 0);
    }

    #[test]
    fn test_large_transaction_below_threshold() {
        let tx = create_test_transaction("4000.00", Utc::now());
        let result = SARDetectionRules::check_large_transaction(&tx);

        assert!(result.is_none());
    }

    #[test]
    fn test_rapid_movement_detection() {
        let now = Utc::now();
        let transactions = vec![
            create_test_transaction("3000.00", now),
            create_test_transaction("2500.00", now + Duration::hours(2)),
            create_test_transaction("4000.00", now + Duration::hours(5)),
        ];

        let result = SARDetectionRules::check_rapid_movement(&transactions);

        assert!(result.is_some());
        let detection = result.unwrap();
        assert_eq!(detection.activity_type, "RAPID_MOVEMENT");
        assert_eq!(detection.transaction_ids.len(), 3);
    }

    #[test]
    fn test_structuring_detection() {
        let now = Utc::now();
        let transactions = vec![
            create_test_transaction("9500.00", now),
            create_test_transaction("9200.00", now + Duration::days(2)),
        ];

        let result = SARDetectionRules::check_structuring(&transactions);

        assert!(result.is_some());
        let detection = result.unwrap();
        assert_eq!(detection.activity_type, "STRUCTURING");
        assert_eq!(detection.detection_rule, "STRUCTURING_PATTERN");
    }

    #[test]
    fn test_sanctioned_jurisdiction_detection() {
        let mut tx = create_test_transaction("5000.00", Utc::now());
        tx.source_jurisdiction = Some("KP".to_string()); // North Korea

        let sanctioned = vec!["KP".to_string(), "IR".to_string(), "SY".to_string()];
        let result = SARDetectionRules::check_sanctioned_jurisdiction(&tx, &sanctioned);

        assert!(result.is_some());
        let detection = result.unwrap();
        assert_eq!(detection.activity_type, "SANCTIONED_JURISDICTION");
        assert_eq!(detection.risk_score, 95);
    }

    #[test]
    fn test_risk_score_calculation() {
        let score_5k = SARDetectionRules::calculate_large_transaction_risk_score(
            &Decimal::from_str("5000.00").unwrap(),
        );
        let score_50k = SARDetectionRules::calculate_large_transaction_risk_score(
            &Decimal::from_str("50000.00").unwrap(),
        );
        let score_100k = SARDetectionRules::calculate_large_transaction_risk_score(
            &Decimal::from_str("100000.00").unwrap(),
        );

        assert!(score_5k < score_50k);
        assert!(score_50k < score_100k);
        assert!(score_100k <= 100);
    }
}
