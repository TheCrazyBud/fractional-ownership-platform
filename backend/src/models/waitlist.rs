use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

/// Waitlist entry model representing a landing page signup
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct WaitlistEntry {
    pub id: Uuid,
    pub email: String,
    pub full_name: String,
    pub investor_type: String,
    pub interests: Vec<String>,
    pub referral_source: Option<String>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub utm_params: Option<serde_json::Value>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub invited_at: Option<DateTime<Utc>>,
    pub converted_at: Option<DateTime<Utc>>,
}

/// Investor type enum
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "VARCHAR", rename_all = "lowercase")]
pub enum InvestorType {
    Individual,
    Institutional,
    Accredited,
}

impl std::fmt::Display for InvestorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InvestorType::Individual => write!(f, "individual"),
            InvestorType::Institutional => write!(f, "institutional"),
            InvestorType::Accredited => write!(f, "accredited"),
        }
    }
}

impl std::str::FromStr for InvestorType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "individual" => Ok(InvestorType::Individual),
            "institutional" => Ok(InvestorType::Institutional),
            "accredited" => Ok(InvestorType::Accredited),
            _ => Err(format!("Invalid investor type: {}", s)),
        }
    }
}

/// Waitlist entry status enum
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "VARCHAR", rename_all = "lowercase")]
pub enum WaitlistStatus {
    Pending,
    Confirmed,
    Invited,
    Converted,
}

impl std::fmt::Display for WaitlistStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WaitlistStatus::Pending => write!(f, "pending"),
            WaitlistStatus::Confirmed => write!(f, "confirmed"),
            WaitlistStatus::Invited => write!(f, "invited"),
            WaitlistStatus::Converted => write!(f, "converted"),
        }
    }
}

impl std::str::FromStr for WaitlistStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "pending" => Ok(WaitlistStatus::Pending),
            "confirmed" => Ok(WaitlistStatus::Confirmed),
            "invited" => Ok(WaitlistStatus::Invited),
            "converted" => Ok(WaitlistStatus::Converted),
            _ => Err(format!("Invalid waitlist status: {}", s)),
        }
    }
}

/// UTM parameters for marketing attribution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UTMParameters {
    pub source: Option<String>,
    pub medium: Option<String>,
    pub campaign: Option<String>,
    pub term: Option<String>,
    pub content: Option<String>,
}

/// Request to create a new waitlist entry
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateWaitlistRequest {
    #[validate(email(message = "Invalid email format"))]
    #[validate(length(max = 254, message = "Email must be at most 254 characters"))]
    pub email: String,

    #[validate(length(min = 2, max = 100, message = "Name must be between 2 and 100 characters"))]
    pub full_name: String,

    pub investor_type: String,

    #[validate(length(min = 1, message = "At least one interest is required"))]
    pub interests: Vec<String>,

    #[validate(length(max = 100, message = "Referral source must be at most 100 characters"))]
    pub referral_source: Option<String>,

    pub utm_params: Option<UTMParameters>,
}

/// Response after creating a waitlist entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaitlistResponse {
    pub success: bool,
    pub entry: Option<WaitlistEntry>,
    pub message: String,
}

/// Waitlist analytics data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaitlistAnalytics {
    pub total_signups: i64,
    pub signups_by_date: Vec<SignupsByDate>,
    pub signups_by_source: Vec<SignupsBySource>,
    pub signups_by_investor_type: Vec<SignupsByInvestorType>,
    pub conversion_rate: f64,
    pub top_interests: Vec<InterestCount>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SignupsByDate {
    pub date: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SignupsBySource {
    pub source: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SignupsByInvestorType {
    pub investor_type: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct InterestCount {
    pub interest: String,
    pub count: i64,
}

impl WaitlistEntry {
    /// Check if the entry has been confirmed
    pub fn is_confirmed(&self) -> bool {
        self.confirmed_at.is_some()
    }

    /// Check if the entry has been invited
    pub fn is_invited(&self) -> bool {
        self.invited_at.is_some()
    }

    /// Check if the entry has converted to a user
    pub fn is_converted(&self) -> bool {
        self.converted_at.is_some()
    }

    /// Get the current status as an enum
    pub fn get_status(&self) -> Result<WaitlistStatus, String> {
        self.status.parse()
    }

    /// Get the investor type as an enum
    pub fn get_investor_type(&self) -> Result<InvestorType, String> {
        self.investor_type.parse()
    }
}

impl CreateWaitlistRequest {
    /// Validate the request data
    pub fn validate_data(&self) -> Result<(), String> {
        // Validate email format
        if !self.is_valid_email(&self.email) {
            return Err("Invalid email format".to_string());
        }

        // Validate name length
        if self.full_name.len() < 2 || self.full_name.len() > 100 {
            return Err("Name must be between 2 and 100 characters".to_string());
        }

        // Validate investor type
        if self.investor_type.parse::<InvestorType>().is_err() {
            return Err("Invalid investor type".to_string());
        }

        // Validate interests
        if self.interests.is_empty() {
            return Err("At least one interest is required".to_string());
        }

        if self.interests.len() > 10 {
            return Err("Maximum 10 interests allowed".to_string());
        }

        for interest in &self.interests {
            if interest.len() > 50 {
                return Err("Each interest must be at most 50 characters".to_string());
            }
        }

        // Validate referral source length
        if let Some(ref source) = self.referral_source {
            if source.len() > 100 {
                return Err("Referral source must be at most 100 characters".to_string());
            }
        }

        Ok(())
    }

    /// Check if email is valid using basic regex
    fn is_valid_email(&self, email: &str) -> bool {
        let email_regex = regex::Regex::new(r"^[^\s@]+@[^\s@]+\.[^\s@]+$").unwrap();
        email_regex.is_match(email) && email.len() >= 3 && email.len() <= 254
    }

    /// Sanitize input data to prevent XSS and injection attacks
    pub fn sanitize(&mut self) {
        self.email = self.email.trim().to_lowercase();
        self.full_name = self.sanitize_text(&self.full_name);
        self.investor_type = self.investor_type.trim().to_lowercase();
        self.interests = self.interests.iter().map(|i| self.sanitize_text(i)).collect();
        if let Some(ref source) = self.referral_source {
            self.referral_source = Some(self.sanitize_text(source));
        }
    }

    /// Sanitize text by removing HTML tags and special characters
    fn sanitize_text(&self, text: &str) -> String {
        text.trim()
            .replace('<', "")
            .replace('>', "")
            .replace('"', "")
            .replace('\'', "")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_investor_type_from_str() {
        assert_eq!("individual".parse::<InvestorType>().unwrap(), InvestorType::Individual);
        assert_eq!("institutional".parse::<InvestorType>().unwrap(), InvestorType::Institutional);
        assert_eq!("accredited".parse::<InvestorType>().unwrap(), InvestorType::Accredited);
        assert!("invalid".parse::<InvestorType>().is_err());
    }

    #[test]
    fn test_waitlist_status_from_str() {
        assert_eq!("pending".parse::<WaitlistStatus>().unwrap(), WaitlistStatus::Pending);
        assert_eq!("confirmed".parse::<WaitlistStatus>().unwrap(), WaitlistStatus::Confirmed);
        assert_eq!("invited".parse::<WaitlistStatus>().unwrap(), WaitlistStatus::Invited);
        assert_eq!("converted".parse::<WaitlistStatus>().unwrap(), WaitlistStatus::Converted);
        assert!("invalid".parse::<WaitlistStatus>().is_err());
    }

    #[test]
    fn test_validate_email() {
        let mut request = CreateWaitlistRequest {
            email: "test@example.com".to_string(),
            full_name: "John Doe".to_string(),
            investor_type: "individual".to_string(),
            interests: vec!["real-estate".to_string()],
            referral_source: None,
            utm_params: None,
        };

        assert!(request.validate_data().is_ok());

        request.email = "invalid-email".to_string();
        assert!(request.validate_data().is_err());
    }

    #[test]
    fn test_validate_name_length() {
        let mut request = CreateWaitlistRequest {
            email: "test@example.com".to_string(),
            full_name: "J".to_string(),
            investor_type: "individual".to_string(),
            interests: vec!["real-estate".to_string()],
            referral_source: None,
            utm_params: None,
        };

        assert!(request.validate_data().is_err());

        request.full_name = "John Doe".to_string();
        assert!(request.validate_data().is_ok());
    }

    #[test]
    fn test_validate_interests() {
        let mut request = CreateWaitlistRequest {
            email: "test@example.com".to_string(),
            full_name: "John Doe".to_string(),
            investor_type: "individual".to_string(),
            interests: vec![],
            referral_source: None,
            utm_params: None,
        };

        assert!(request.validate_data().is_err());

        request.interests = vec!["real-estate".to_string()];
        assert!(request.validate_data().is_ok());
    }

    #[test]
    fn test_sanitize_input() {
        let mut request = CreateWaitlistRequest {
            email: "  TEST@EXAMPLE.COM  ".to_string(),
            full_name: "<script>alert('xss')</script>John Doe".to_string(),
            investor_type: "  INDIVIDUAL  ".to_string(),
            interests: vec!["<b>real-estate</b>".to_string()],
            referral_source: Some("'Google'".to_string()),
            utm_params: None,
        };

        request.sanitize();

        assert_eq!(request.email, "test@example.com");
        assert!(!request.full_name.contains('<'));
        assert!(!request.full_name.contains('>'));
        assert_eq!(request.investor_type, "individual");
    }
}
