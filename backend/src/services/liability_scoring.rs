use crate::error::AppError;
use crate::models::damage::*;
use crate::models::booking::UsageBooking;
use crate::repositories::damage::DamageRepository;
use crate::repositories::booking::BookingRepository;
use chrono::{NaiveDateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Liability scoring service for automated damage liability determination
/// Requirements: 22.1, 22.2, 22.3, 22.4, 22.5
pub struct LiabilityScoringService {
    damage_repo: DamageRepository,
    booking_repo: BookingRepository,
}

impl LiabilityScoringService {
    pub fn new(damage_repo: DamageRepository, booking_repo: BookingRepository) -> Self {
        Self {
            damage_repo,
            booking_repo,
        }
    }

    /// Calculate comprehensive liability score for a damage report
    /// Requirements: 22.1, 22.2, 22.3, 22.4, 22.5
    pub async fn calculate_liability_score(
        &self,
        damage_report_id: Uuid,
    ) -> Result<LiabilityScore, AppError> {
        // Get the damage report
        let report = self
            .damage_repo
            .get_damage_report(damage_report_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Damage report not found".to_string()))?;

        // Get investigation if exists
        let investigation = self
            .damage_repo
            .get_investigation_by_report(damage_report_id)
            .await?;

        // Get recent bookings for the asset
        let bookings = self
            .booking_repo
            .get_bookings_by_asset(report.asset_id)
            .await?;

        // Calculate individual scores
        let temporal_score = self
            .analyze_temporal_proximity(&report, &bookings)
            .await?;
        let evidence_score = self.assess_evidence_strength(&investigation).await?;
        let pattern_score = self
            .evaluate_pattern_history(report.reported_by, report.asset_id)
            .await?;
        let usage_score = self.analyze_usage_correlation(&report, &bookings).await?;

        // Calculate weighted overall score (0-100)
        // Weights: Temporal 40%, Evidence 30%, Pattern 20%, Usage 10%
        let overall_score = (temporal_score.score * 0.40
            + evidence_score.score * 0.30
            + pattern_score.score * 0.20
            + usage_score * 0.10)
            * 100.0;

        let overall_score_int = overall_score.round() as i32;

        // Determine confidence level
        let confidence_level = match overall_score_int {
            0..=40 => ConfidenceLevel::Low,
            41..=70 => ConfidenceLevel::Medium,
            71..=90 => ConfidenceLevel::High,
            _ => ConfidenceLevel::VeryHigh,
        };

        // Recommend liability type
        let recommended_liability = self.recommend_liability_type(
            overall_score_int,
            temporal_score.overlapping_bookings.len(),
        );

        // Generate reasoning
        let reasoning = self.generate_reasoning(
            &temporal_score,
            &evidence_score,
            &pattern_score,
            usage_score,
            overall_score_int,
        );

        Ok(LiabilityScore {
            damage_report_id,
            overall_score: overall_score_int,
            temporal_proximity_score: temporal_score.score,
            evidence_strength_score: evidence_score.score,
            pattern_history_score: pattern_score.score,
            usage_correlation_score: usage_score,
            recommended_liability,
            confidence_level,
            reasoning,
            calculated_at: Utc::now().naive_utc(),
        })
    }

    /// Analyze temporal proximity between damage discovery and recent bookings
    /// Requirements: 22.2
    pub async fn analyze_temporal_proximity(
        &self,
        damage_report: &DamageReport,
        bookings: &[UsageBooking],
    ) -> Result<TemporalProximityScore, AppError> {
        // Find bookings that ended before damage discovery
        let mut relevant_bookings: Vec<_> = bookings
            .iter()
            .filter(|b| {
                b.end_time.naive_utc() <= damage_report.discovery_timestamp
            })
            .collect();

        // Sort by end time (most recent first)
        relevant_bookings.sort_by(|a, b| b.end_time.cmp(&a.end_time));

        let most_recent_user = relevant_bookings.first().map(|b| b.user_id);

        // Calculate hours since last booking
        let hours_since_last_booking = if let Some(last_booking) = relevant_bookings.first() {
            let duration = damage_report.discovery_timestamp - last_booking.end_time.naive_utc();
            duration.num_hours()
        } else {
            // No recent bookings, very low temporal score
            i64::MAX
        };

        // Find overlapping bookings (bookings that were active around damage discovery)
        let overlapping_bookings: Vec<Uuid> = bookings
            .iter()
            .filter(|b| {
                let start = b.start_time.naive_utc();
                let end = b.end_time.naive_utc();
                let discovery = damage_report.discovery_timestamp;
                
                // Booking overlaps if it was active within 48 hours of discovery
                (start <= discovery && end >= discovery)
                    || (discovery - end).num_hours().abs() <= 48
            })
            .map(|b| b.user_id)
            .collect();

        // Calculate temporal score based on time elapsed
        let score = self.calculate_temporal_score(hours_since_last_booking);

        Ok(TemporalProximityScore {
            score,
            hours_since_last_booking,
            most_recent_user,
            overlapping_bookings,
        })
    }

    /// Calculate temporal score from hours elapsed
    fn calculate_temporal_score(&self, hours: i64) -> f64 {
        match hours {
            0..=24 => 1.0,      // Within 24 hours: Very likely
            25..=72 => 0.8,     // Within 3 days: Likely
            73..=168 => 0.5,    // Within 1 week: Possible
            169..=336 => 0.3,   // Within 2 weeks: Less likely
            _ => 0.1,           // Over 2 weeks: Unlikely
        }
    }

    /// Assess evidence strength from investigation
    /// Requirements: 22.3
    pub async fn assess_evidence_strength(
        &self,
        investigation: &Option<DamageInvestigation>,
    ) -> Result<EvidenceStrengthScore, AppError> {
        if let Some(inv) = investigation {
            let photo_count = if let Some(evidence) = &inv.evidence_collected {
                evidence
                    .as_array()
                    .map(|arr| arr.len())
                    .unwrap_or(0)
            } else {
                0
            };

            let has_investigation_notes = inv.investigation_notes.is_some()
                && !inv.investigation_notes.as_ref().unwrap().is_empty();

            let evidence_items_count = if let Some(evidence) = &inv.evidence_collected {
                evidence
                    .as_object()
                    .map(|obj| obj.len())
                    .unwrap_or(0)
            } else {
                0
            };

            let score = self.calculate_evidence_score(
                photo_count,
                has_investigation_notes,
                evidence_items_count,
            );

            let quality_assessment = match score {
                s if s >= 0.8 => "Excellent evidence quality".to_string(),
                s if s >= 0.6 => "Good evidence quality".to_string(),
                s if s >= 0.4 => "Moderate evidence quality".to_string(),
                s if s >= 0.2 => "Limited evidence".to_string(),
                _ => "Minimal evidence".to_string(),
            };

            Ok(EvidenceStrengthScore {
                score,
                photo_count,
                has_investigation_notes,
                evidence_items_count,
                quality_assessment,
            })
        } else {
            // No investigation yet
            Ok(EvidenceStrengthScore {
                score: 0.0,
                photo_count: 0,
                has_investigation_notes: false,
                evidence_items_count: 0,
                quality_assessment: "No investigation conducted".to_string(),
            })
        }
    }

    /// Calculate evidence score from components
    fn calculate_evidence_score(
        &self,
        photo_count: usize,
        has_notes: bool,
        evidence_count: usize,
    ) -> f64 {
        let photo_score = (photo_count as f64 * 0.2).min(0.5);
        let notes_score = if has_notes { 0.3 } else { 0.0 };
        let evidence_score = (evidence_count as f64 * 0.1).min(0.2);

        (photo_score + notes_score + evidence_score).min(1.0)
    }

    /// Evaluate pattern history for user and asset
    /// Requirements: 22.4
    pub async fn evaluate_pattern_history(
        &self,
        user_id: Uuid,
        asset_id: Uuid,
    ) -> Result<PatternHistoryScore, AppError> {
        // Get user's damage history across all assets
        let user_damage_reports = self.damage_repo.get_user_damage_reports(user_id).await?;
        let user_damage_count = user_damage_reports.len();

        // Get asset's damage history
        let asset_damage_reports = self.damage_repo.get_asset_damage_reports(asset_id).await?;
        let asset_damage_count = asset_damage_reports.len();

        // Determine if user is repeat offender (3+ attributable damages)
        let user_is_repeat_offender = user_damage_reports
            .iter()
            .filter(|r| r.damage_type == DamageType::Attributable)
            .count()
            >= 3;

        // Determine if asset has frequent damage (5+ reports)
        let asset_has_frequent_damage = asset_damage_count >= 5;

        // Calculate pattern score
        let score = self.calculate_pattern_score(user_damage_count, asset_damage_count);

        Ok(PatternHistoryScore {
            score,
            user_damage_count,
            asset_damage_count,
            user_is_repeat_offender,
            asset_has_frequent_damage,
        })
    }

    /// Calculate pattern score from damage counts
    fn calculate_pattern_score(&self, user_damage_count: usize, asset_damage_count: usize) -> f64 {
        let user_factor: f64 = match user_damage_count {
            0 => 0.0,
            1 => 0.3,
            2 => 0.6,
            _ => 1.0,
        };

        let asset_factor: f64 = if asset_damage_count > 5 { 0.5 } else { 0.0 };

        (user_factor + asset_factor).min(1.0)
    }

    /// Analyze usage correlation
    /// Requirements: 22.5
    pub async fn analyze_usage_correlation(
        &self,
        damage_report: &DamageReport,
        bookings: &[UsageBooking],
    ) -> Result<f64, AppError> {
        // If damage is linked to a specific booking, high correlation
        if damage_report.booking_id.is_some() {
            return Ok(1.0);
        }

        // Check if there were recent bookings
        let recent_bookings = bookings
            .iter()
            .filter(|b| {
                let hours_diff = damage_report.discovery_timestamp
                    .signed_duration_since(b.end_time.naive_utc())
                    .num_hours()
                    .abs();
                hours_diff <= 168 // Within 1 week
            })
            .count();

        // More recent bookings = higher correlation
        let score = match recent_bookings {
            0 => 0.1,
            1 => 0.5,
            2 => 0.7,
            _ => 0.9,
        };

        Ok(score)
    }

    /// Recommend liability type based on score and context
    /// Requirements: 22.6, 22.7, 22.8
    fn recommend_liability_type(&self, score: i32, overlapping_count: usize) -> LiabilityType {
        match (score, overlapping_count) {
            (80..=100, 0) => LiabilityType::Full, // High confidence, single user
            (80..=100, _) => LiabilityType::Shared, // High confidence, multiple users
            (50..=79, _) => LiabilityType::Shared,  // Medium confidence
            _ => LiabilityType::Collective,         // Low confidence or unclear
        }
    }

    /// Generate human-readable reasoning for the liability determination
    fn generate_reasoning(
        &self,
        temporal: &TemporalProximityScore,
        evidence: &EvidenceStrengthScore,
        pattern: &PatternHistoryScore,
        usage: f64,
        overall_score: i32,
    ) -> String {
        let mut reasons = Vec::new();

        // Temporal reasoning
        if temporal.score >= 0.8 {
            reasons.push(format!(
                "Damage discovered {} hours after last booking (very recent)",
                temporal.hours_since_last_booking
            ));
        } else if temporal.score >= 0.5 {
            reasons.push(format!(
                "Damage discovered {} hours after last booking (recent)",
                temporal.hours_since_last_booking
            ));
        } else {
            reasons.push(format!(
                "Damage discovered {} hours after last booking (not recent)",
                temporal.hours_since_last_booking
            ));
        }

        if !temporal.overlapping_bookings.is_empty() {
            reasons.push(format!(
                "{} users had overlapping bookings around damage discovery",
                temporal.overlapping_bookings.len()
            ));
        }

        // Evidence reasoning
        reasons.push(format!("Evidence quality: {}", evidence.quality_assessment));
        if evidence.photo_count > 0 {
            reasons.push(format!("{} photos provided", evidence.photo_count));
        }

        // Pattern reasoning
        if pattern.user_is_repeat_offender {
            reasons.push("User has history of causing damage (repeat offender)".to_string());
        }
        if pattern.asset_has_frequent_damage {
            reasons.push("Asset has frequent damage history".to_string());
        }

        // Usage reasoning
        if usage >= 0.8 {
            reasons.push("Strong correlation with recent usage".to_string());
        }

        // Overall conclusion
        let conclusion = match overall_score {
            80..=100 => "High confidence in liability determination",
            50..=79 => "Moderate confidence in liability determination",
            _ => "Low confidence - recommend collective liability",
        };

        format!("{}. {}", reasons.join(". "), conclusion)
    }

    /// Generate liability allocation recommendations
    /// Requirements: 22.6, 22.7, 22.8, 22.9
    pub async fn recommend_liability_allocation(
        &self,
        liability_score: &LiabilityScore,
    ) -> Result<Vec<LiabilityAllocationRecommendation>, AppError> {
        let report = self
            .damage_repo
            .get_damage_report(liability_score.damage_report_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Damage report not found".to_string()))?;

        match liability_score.recommended_liability {
            LiabilityType::Full => {
                // Single user 100% responsible
                if let Some(user_id) = self.identify_responsible_user(&report).await? {
                    Ok(vec![LiabilityAllocationRecommendation {
                        user_id,
                        liability_percentage: Decimal::from(100),
                        reasoning: "User identified as solely responsible based on temporal proximity and evidence".to_string(),
                        confidence: liability_score.overall_score as f64 / 100.0,
                    }])
                } else {
                    // Fallback to collective if can't identify user
                    self.generate_collective_allocation(&report).await
                }
            }
            LiabilityType::Shared => {
                // Multiple users share responsibility
                self.generate_shared_allocation(&report, liability_score).await
            }
            LiabilityType::Collective => {
                // All co-owners share equally
                self.generate_collective_allocation(&report).await
            }
        }
    }

    /// Identify the most likely responsible user
    async fn identify_responsible_user(
        &self,
        report: &DamageReport,
    ) -> Result<Option<Uuid>, AppError> {
        // If linked to booking, use that user
        if let Some(booking_id) = report.booking_id {
            let booking = self.booking_repo.get_booking(booking_id).await?;
            return Ok(Some(booking.user_id));
        }

        // Otherwise, find most recent booking user
        let bookings = self.booking_repo.get_bookings_by_asset(report.asset_id).await?;
        let mut relevant: Vec<_> = bookings
            .iter()
            .filter(|b| b.end_time.naive_utc() <= report.discovery_timestamp)
            .collect();

        relevant.sort_by(|a, b| b.end_time.cmp(&a.end_time));

        Ok(relevant.first().map(|b| b.user_id))
    }

    /// Generate shared liability allocation
    async fn generate_shared_allocation(
        &self,
        report: &DamageReport,
        score: &LiabilityScore,
    ) -> Result<Vec<LiabilityAllocationRecommendation>, AppError> {
        let bookings = self.booking_repo.get_bookings_by_asset(report.asset_id).await?;

        // Find users with bookings around damage time
        let relevant_users: Vec<Uuid> = bookings
            .iter()
            .filter(|b| {
                let hours_diff = report.discovery_timestamp
                    .signed_duration_since(b.end_time.naive_utc())
                    .num_hours()
                    .abs();
                hours_diff <= 72 // Within 3 days
            })
            .map(|b| b.user_id)
            .collect();

        if relevant_users.is_empty() {
            return self.generate_collective_allocation(report).await;
        }

        // Split liability equally among relevant users
        let percentage = Decimal::from(100) / Decimal::from(relevant_users.len());

        Ok(relevant_users
            .into_iter()
            .map(|user_id| LiabilityAllocationRecommendation {
                user_id,
                liability_percentage: percentage,
                reasoning: "Shared responsibility based on temporal proximity to damage".to_string(),
                confidence: score.overall_score as f64 / 100.0,
            })
            .collect())
    }

    /// Generate collective liability allocation (all co-owners)
    async fn generate_collective_allocation(
        &self,
        report: &DamageReport,
    ) -> Result<Vec<LiabilityAllocationRecommendation>, AppError> {
        // Get all co-owners of the asset
        // This would need to query ownership records
        // For now, return empty vec - would need ownership repository
        Ok(vec![])
    }
}

/// Overall liability score for a damage report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiabilityScore {
    pub damage_report_id: Uuid,
    pub overall_score: i32, // 0-100
    pub temporal_proximity_score: f64,
    pub evidence_strength_score: f64,
    pub pattern_history_score: f64,
    pub usage_correlation_score: f64,
    pub recommended_liability: LiabilityType,
    pub confidence_level: ConfidenceLevel,
    pub reasoning: String,
    pub calculated_at: NaiveDateTime,
}

/// Confidence level for liability determination
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum ConfidenceLevel {
    Low,      // 0-40
    Medium,   // 41-70
    High,     // 71-90
    VeryHigh, // 91-100
}

/// Temporal proximity analysis result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemporalProximityScore {
    pub score: f64, // 0.0-1.0
    pub hours_since_last_booking: i64,
    pub most_recent_user: Option<Uuid>,
    pub overlapping_bookings: Vec<Uuid>,
}

/// Evidence strength assessment result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceStrengthScore {
    pub score: f64, // 0.0-1.0
    pub photo_count: usize,
    pub has_investigation_notes: bool,
    pub evidence_items_count: usize,
    pub quality_assessment: String,
}

/// Pattern history evaluation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternHistoryScore {
    pub score: f64, // 0.0-1.0
    pub user_damage_count: usize,
    pub asset_damage_count: usize,
    pub user_is_repeat_offender: bool,
    pub asset_has_frequent_damage: bool,
}

/// Liability allocation recommendation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiabilityAllocationRecommendation {
    pub user_id: Uuid,
    pub liability_percentage: Decimal,
    pub reasoning: String,
    pub confidence: f64,
}
