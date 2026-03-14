# Phase 2.2: Liability Scoring Algorithm - Implementation Plan

## Overview

This document outlines the implementation of Phase 2.2 from the Comprehensive Implementation Roadmap, focusing on automated liability scoring for damage reports.

**Timeline**: Weeks 11-12
**Status**: 🚧 In Progress
**Start Date**: February 4, 2026

---

## Objectives

Build an intelligent liability scoring system that automatically determines:
1. **Who is responsible** for damage (single user, multiple users, or collective)
2. **Degree of responsibility** (0-100 confidence score)
3. **Liability allocation** (percentage split among responsible parties)

---

## Key Features

### 1. Temporal Proximity Analysis
- Analyze time between booking and damage discovery
- Weight liability based on recency of usage
- Consider overlapping bookings

### 2. Evidence Strength Assessment
- Evaluate photo quality and relevance
- Assess witness testimony credibility
- Analyze investigation notes

### 3. Pattern History Evaluation
- Review user's historical damage patterns
- Consider asset's damage history
- Identify repeat offenders

### 4. Usage Correlation
- Link damage to specific booking periods
- Analyze usage intensity during booking
- Consider booking duration

### 5. Automated Scoring
- Generate 0-100 liability confidence score
- Recommend liability type (Full, Shared, Collective)
- Suggest percentage allocation for shared liability

---

## Implementation Components

### 1. Liability Scoring Service
**File**: `backend/src/services/liability_scoring.rs`

**Key Methods**:
```rust
pub async fn calculate_liability_score(
    &self,
    damage_report_id: Uuid,
) -> Result<LiabilityScore, AppError>

pub async fn analyze_temporal_proximity(
    &self,
    damage_report: &DamageReport,
    bookings: &[UsageBooking],
) -> Result<TemporalProximityScore, AppError>

pub async fn assess_evidence_strength(
    &self,
    investigation: &DamageInvestigation,
) -> Result<EvidenceStrengthScore, AppError>

pub async fn evaluate_pattern_history(
    &self,
    user_id: Uuid,
    asset_id: Uuid,
) -> Result<PatternHistoryScore, AppError>

pub async fn recommend_liability_allocation(
    &self,
    liability_score: &LiabilityScore,
) -> Result<Vec<LiabilityAllocationRecommendation>, AppError>
```

### 2. Evidence Analysis Service
**File**: `backend/src/services/evidence_analysis.rs`

**Key Methods**:
```rust
pub async fn analyze_photos(
    &self,
    photo_urls: &[String],
) -> Result<PhotoAnalysisResult, AppError>

pub async fn analyze_investigation_notes(
    &self,
    notes: &str,
) -> Result<NotesAnalysisResult, AppError>

pub async fn calculate_evidence_confidence(
    &self,
    evidence: &serde_json::Value,
) -> Result<f64, AppError>
```

### 3. Background Job
**File**: `backend/src/jobs/liability_calculator.rs`

**Purpose**: Automatically calculate liability scores for assessed damage reports

**Schedule**: Every 15 minutes

---

## Data Models

### LiabilityScore
```rust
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

pub enum ConfidenceLevel {
    Low,      // 0-40
    Medium,   // 41-70
    High,     // 71-90
    VeryHigh, // 91-100
}
```

### LiabilityAllocationRecommendation
```rust
pub struct LiabilityAllocationRecommendation {
    pub user_id: Uuid,
    pub liability_percentage: Decimal,
    pub reasoning: String,
    pub confidence: f64,
}
```

### TemporalProximityScore
```rust
pub struct TemporalProximityScore {
    pub score: f64, // 0.0-1.0
    pub hours_since_last_booking: i64,
    pub most_recent_user: Option<Uuid>,
    pub overlapping_bookings: Vec<Uuid>,
}
```

### EvidenceStrengthScore
```rust
pub struct EvidenceStrengthScore {
    pub score: f64, // 0.0-1.0
    pub photo_count: usize,
    pub has_investigation_notes: bool,
    pub evidence_items_count: usize,
    pub quality_assessment: String,
}
```

### PatternHistoryScore
```rust
pub struct PatternHistoryScore {
    pub score: f64, // 0.0-1.0
    pub user_damage_count: usize,
    pub asset_damage_count: usize,
    pub user_is_repeat_offender: bool,
    pub asset_has_frequent_damage: bool,
}
```

---

## Scoring Algorithm

### Overall Liability Score Calculation

```
Overall Score = (
    Temporal Proximity * 0.40 +
    Evidence Strength * 0.30 +
    Pattern History * 0.20 +
    Usage Correlation * 0.10
) * 100
```

### Temporal Proximity Scoring

```rust
fn calculate_temporal_score(hours_since_booking: i64) -> f64 {
    match hours_since_booking {
        0..=24 => 1.0,      // Within 24 hours: Very likely
        25..=72 => 0.8,     // Within 3 days: Likely
        73..=168 => 0.5,    // Within 1 week: Possible
        169..=336 => 0.3,   // Within 2 weeks: Less likely
        _ => 0.1,           // Over 2 weeks: Unlikely
    }
}
```

### Evidence Strength Scoring

```rust
fn calculate_evidence_score(
    photo_count: usize,
    has_notes: bool,
    evidence_count: usize,
) -> f64 {
    let photo_score = (photo_count as f64 * 0.2).min(0.5);
    let notes_score = if has_notes { 0.3 } else { 0.0 };
    let evidence_score = (evidence_count as f64 * 0.1).min(0.2);
    
    (photo_score + notes_score + evidence_score).min(1.0)
}
```

### Pattern History Scoring

```rust
fn calculate_pattern_score(
    user_damage_count: usize,
    asset_damage_count: usize,
) -> f64 {
    let user_factor = match user_damage_count {
        0 => 0.0,
        1 => 0.3,
        2 => 0.6,
        _ => 1.0,
    };
    
    let asset_factor = if asset_damage_count > 5 { 0.5 } else { 0.0 };
    
    (user_factor + asset_factor).min(1.0)
}
```

---

## Liability Type Recommendation

### Decision Logic

```rust
fn recommend_liability_type(score: i32, overlapping_bookings: usize) -> LiabilityType {
    match (score, overlapping_bookings) {
        (80..=100, 0) => LiabilityType::Full,        // High confidence, single user
        (80..=100, _) => LiabilityType::Shared,      // High confidence, multiple users
        (50..=79, _) => LiabilityType::Shared,       // Medium confidence
        _ => LiabilityType::Collective,              // Low confidence or unclear
    }
}
```

---

## Integration Points

### With Phase 2.1 (Damage Reporting)
- Read damage reports and investigations
- Update investigation with liability score
- Trigger liability allocation based on score

### With Phase 1 (Risk Scoring)
- Consider user risk scores in pattern analysis
- Flag high-risk users for manual review
- Adjust confidence based on user history

### With Booking System
- Analyze booking patterns
- Identify overlapping bookings
- Calculate usage intensity

---

## API Endpoints

### Calculate Liability Score
```
POST /api/damage/reports/{report_id}/calculate-liability
Response: LiabilityScore
```

### Get Liability Recommendations
```
GET /api/damage/reports/{report_id}/liability-recommendations
Response: Vec<LiabilityAllocationRecommendation>
```

### Recalculate Score
```
POST /api/damage/reports/{report_id}/recalculate-liability
Response: LiabilityScore
```

---

## Testing Strategy

### Unit Tests
- Temporal proximity calculations
- Evidence strength assessment
- Pattern history evaluation
- Score weighting and aggregation

### Integration Tests
- End-to-end liability scoring
- Recommendation generation
- Background job processing

### Test Cases
1. **Single User, Recent Damage**: Score 90+, Full liability
2. **Multiple Users, Overlapping**: Score 80+, Shared liability
3. **Old Damage, No Evidence**: Score <50, Collective liability
4. **Repeat Offender**: Higher pattern score, Full liability
5. **Wear and Tear**: Low temporal score, Collective liability

---

## Success Metrics

### Accuracy Metrics
- Liability prediction accuracy: > 85%
- False positive rate: < 10%
- Manual override rate: < 15%

### Performance Metrics
- Score calculation time: < 2 seconds
- Background job execution: < 30 seconds
- API response time: < 500ms

### Business Metrics
- Dispute rate reduction: > 30%
- Resolution time reduction: > 40%
- User satisfaction: > 4.5/5

---

## Implementation Steps

### Step 1: Core Scoring Service (Day 1-2)
- [ ] Create `liability_scoring.rs` service
- [ ] Implement temporal proximity analysis
- [ ] Implement evidence strength assessment
- [ ] Implement pattern history evaluation
- [ ] Implement overall score calculation

### Step 2: Evidence Analysis Service (Day 3-4)
- [ ] Create `evidence_analysis.rs` service
- [ ] Implement photo analysis
- [ ] Implement notes analysis
- [ ] Implement confidence calculation

### Step 3: Recommendation Engine (Day 5-6)
- [ ] Implement liability type recommendation
- [ ] Implement allocation percentage calculation
- [ ] Generate reasoning explanations

### Step 4: Background Job (Day 7)
- [ ] Create `liability_calculator.rs` job
- [ ] Implement automatic scoring for assessed reports
- [ ] Add error handling and logging

### Step 5: API Integration (Day 8-9)
- [ ] Add endpoints to damage handlers
- [ ] Integrate with Phase 2.1 workflow
- [ ] Add admin override capabilities

### Step 6: Testing & Documentation (Day 10)
- [ ] Write unit tests
- [ ] Write integration tests
- [ ] Update documentation
- [ ] Create usage examples

---

## Next Steps

1. ✅ Create implementation plan (this document)
2. ⏳ Implement core scoring service
3. ⏳ Implement evidence analysis service
4. ⏳ Create background job
5. ⏳ Add API endpoints
6. ⏳ Write tests
7. ⏳ Deploy and monitor

---

**Status**: 🚧 Ready to Start Implementation
**Target Completion**: February 14, 2026
**Dependencies**: Phase 2.1 (Complete ✅)
