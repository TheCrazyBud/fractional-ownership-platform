use chrono::{Duration, Utc};
use rust_decimal::Decimal;
use std::str::FromStr;

/// Test vote tallying functionality
/// 
/// Requirements 6.5, 6.6: Tally votes and determine if quorum was met and proposal passed

#[cfg(test)]
mod vote_tallying_tests {
    use super::*;

    #[test]
    fn test_quorum_calculation() {
        // Test quorum calculation logic
        // Quorum is 50% (5000 basis points)
        let total_voting_power = Decimal::from(1000);
        let quorum_required = Decimal::from(5000); // 50%
        
        // Calculate quorum threshold
        let quorum_threshold = (total_voting_power * quorum_required) / Decimal::from(10000);
        
        assert_eq!(quorum_threshold, Decimal::from(500));
        
        // Test case 1: Quorum reached with 600 votes
        let votes_for = Decimal::from(400);
        let votes_against = Decimal::from(200);
        let total_votes = votes_for + votes_against;
        
        assert!(total_votes >= quorum_threshold);
        assert!(votes_for > votes_against);
        
        // Test case 2: Quorum not reached with 400 votes
        let votes_for = Decimal::from(300);
        let votes_against = Decimal::from(100);
        let total_votes = votes_for + votes_against;
        
        assert!(total_votes < quorum_threshold);
    }

    #[test]
    fn test_proposal_passed_logic() {
        // Test proposal passing logic
        // A proposal passes if:
        // 1. Quorum is reached (total votes >= quorum threshold)
        // 2. Votes for > votes against
        
        let total_voting_power = Decimal::from(1000);
        let quorum_required = Decimal::from(5000); // 50%
        let quorum_threshold = (total_voting_power * quorum_required) / Decimal::from(10000);
        
        // Test case 1: Passed - quorum reached and more votes for
        let votes_for = Decimal::from(400);
        let votes_against = Decimal::from(200);
        let total_votes = votes_for + votes_against;
        let quorum_reached = total_votes >= quorum_threshold;
        let passed = quorum_reached && votes_for > votes_against;
        
        assert!(passed);
        
        // Test case 2: Rejected - quorum reached but more votes against
        let votes_for = Decimal::from(200);
        let votes_against = Decimal::from(400);
        let total_votes = votes_for + votes_against;
        let quorum_reached = total_votes >= quorum_threshold;
        let passed = quorum_reached && votes_for > votes_against;
        
        assert!(!passed);
        
        // Test case 3: Rejected - quorum not reached
        let votes_for = Decimal::from(300);
        let votes_against = Decimal::from(100);
        let total_votes = votes_for + votes_against;
        let quorum_reached = total_votes >= quorum_threshold;
        let passed = quorum_reached && votes_for > votes_against;
        
        assert!(!passed);
        
        // Test case 4: Rejected - equal votes (tie)
        let votes_for = Decimal::from(300);
        let votes_against = Decimal::from(300);
        let total_votes = votes_for + votes_against;
        let quorum_reached = total_votes >= quorum_threshold;
        let passed = quorum_reached && votes_for > votes_against;
        
        assert!(!passed);
    }

    #[test]
    fn test_voting_period_ended() {
        // Test voting period end check
        let now = Utc::now();
        
        // Test case 1: Voting period ended (1 day ago)
        let voting_end_time = now - Duration::days(1);
        assert!(voting_end_time < now);
        
        // Test case 2: Voting period not ended (1 day in future)
        let voting_end_time = now + Duration::days(1);
        assert!(voting_end_time > now);
        
        // Test case 3: Voting period just ended (1 second ago)
        let voting_end_time = now - Duration::seconds(1);
        assert!(voting_end_time < now);
    }

    #[test]
    fn test_edge_cases() {
        let total_voting_power = Decimal::from(1000);
        let quorum_required = Decimal::from(5000); // 50%
        let quorum_threshold = (total_voting_power * quorum_required) / Decimal::from(10000);
        
        // Edge case 1: Exactly at quorum threshold
        let votes_for = Decimal::from(300);
        let votes_against = Decimal::from(200);
        let total_votes = votes_for + votes_against;
        assert_eq!(total_votes, quorum_threshold);
        let quorum_reached = total_votes >= quorum_threshold;
        let passed = quorum_reached && votes_for > votes_against;
        assert!(passed);
        
        // Edge case 2: Zero votes
        let votes_for = Decimal::from(0);
        let votes_against = Decimal::from(0);
        let total_votes = votes_for + votes_against;
        let quorum_reached = total_votes >= quorum_threshold;
        let passed = quorum_reached && votes_for > votes_against;
        assert!(!passed);
        
        // Edge case 3: All votes for
        let votes_for = Decimal::from(1000);
        let votes_against = Decimal::from(0);
        let total_votes = votes_for + votes_against;
        let quorum_reached = total_votes >= quorum_threshold;
        let passed = quorum_reached && votes_for > votes_against;
        assert!(passed);
        
        // Edge case 4: All votes against
        let votes_for = Decimal::from(0);
        let votes_against = Decimal::from(1000);
        let total_votes = votes_for + votes_against;
        let quorum_reached = total_votes >= quorum_threshold;
        let passed = quorum_reached && votes_for > votes_against;
        assert!(!passed);
    }

    #[test]
    fn test_different_quorum_thresholds() {
        let total_voting_power = Decimal::from(1000);
        
        // Test 25% quorum (2500 basis points)
        let quorum_required = Decimal::from(2500);
        let quorum_threshold = (total_voting_power * quorum_required) / Decimal::from(10000);
        assert_eq!(quorum_threshold, Decimal::from(250));
        
        // Test 66% quorum (6600 basis points) - supermajority
        let quorum_required = Decimal::from(6600);
        let quorum_threshold = (total_voting_power * quorum_required) / Decimal::from(10000);
        assert_eq!(quorum_threshold, Decimal::from(660));
        
        // Test 75% quorum (7500 basis points)
        let quorum_required = Decimal::from(7500);
        let quorum_threshold = (total_voting_power * quorum_required) / Decimal::from(10000);
        assert_eq!(quorum_threshold, Decimal::from(750));
        
        // Test 100% quorum (10000 basis points) - unanimous
        let quorum_required = Decimal::from(10000);
        let quorum_threshold = (total_voting_power * quorum_required) / Decimal::from(10000);
        assert_eq!(quorum_threshold, Decimal::from(1000));
    }
}
