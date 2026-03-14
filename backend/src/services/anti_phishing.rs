use crate::error::AppError;
use crate::repositories::user::UserRepository;
use rand::Rng;
use uuid::Uuid;

/// Service for anti-phishing code generation and management
pub struct AntiPhishingService {
    user_repo: UserRepository,
}

impl AntiPhishingService {
    pub fn new(user_repo: UserRepository) -> Self {
        Self { user_repo }
    }

    /// Generate a unique anti-phishing code for a user
    pub async fn generate_code(&self, user_id: Uuid) -> Result<String, AppError> {
        // Generate a random 6-character alphanumeric code
        let code = self.generate_random_code(6);

        // TODO: Store code in user record
        // self.user_repo.update_anti_phishing_code(user_id, &code).await?;

        Ok(code)
    }

    /// Generate a random alphanumeric code
    fn generate_random_code(&self, length: usize) -> String {
        const CHARSET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789"; // Exclude similar chars
        let mut rng = rand::thread_rng();

        (0..length)
            .map(|_| {
                let idx = rng.gen_range(0..CHARSET.len());
                CHARSET[idx] as char
            })
            .collect()
    }

    /// Get user's anti-phishing code
    pub async fn get_user_code(&self, user_id: Uuid) -> Result<Option<String>, AppError> {
        let user = self.user_repo.find_by_id(user_id).await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        // TODO: Get code from user record
        // Ok(user.anti_phishing_code)
        Ok(None)
    }

    /// Verify that a code matches the user's anti-phishing code
    pub async fn verify_code(
        &self,
        user_id: Uuid,
        provided_code: &str,
    ) -> Result<bool, AppError> {
        let user_code = self.get_user_code(user_id).await?;

        match user_code {
            Some(code) => Ok(code.eq_ignore_ascii_case(provided_code)),
            None => Ok(false),
        }
    }

    /// Regenerate anti-phishing code for a user
    pub async fn regenerate_code(&self, user_id: Uuid) -> Result<String, AppError> {
        // Verify user exists
        self.user_repo.find_by_id(user_id).await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        // Generate new code
        self.generate_code(user_id).await
    }

    /// Get anti-phishing code display format for emails/communications
    pub fn format_code_for_display(&self, code: &str) -> String {
        format!("🔒 Your Security Code: {}", code)
    }

    /// Generate HTML snippet for email display
    pub fn generate_email_html(&self, code: &str) -> String {
        format!(
            r#"
            <div style="background-color: #f0f0f0; padding: 15px; border-radius: 5px; margin: 20px 0;">
                <p style="margin: 0; font-size: 14px; color: #666;">
                    <strong>🔒 Your Personal Security Code:</strong>
                </p>
                <p style="margin: 10px 0 0 0; font-size: 24px; font-weight: bold; color: #2c3e50; letter-spacing: 3px;">
                    {}
                </p>
                <p style="margin: 10px 0 0 0; font-size: 12px; color: #999;">
                    This code should appear on all legitimate emails from us. If you receive an email without this code, it may be a phishing attempt.
                </p>
            </div>
            "#,
            code
        )
    }

    /// Validate code format
    pub fn is_valid_code_format(&self, code: &str) -> bool {
        // Code should be 6 characters, alphanumeric, uppercase
        code.len() == 6 && code.chars().all(|c| c.is_ascii_alphanumeric() && c.is_ascii_uppercase())
    }
}

/// Anti-phishing code information
#[derive(Debug, Clone)]
pub struct AntiPhishingCode {
    pub code: String,
    pub user_id: Uuid,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_verified_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_random_code() {
        let service = AntiPhishingService {
            user_repo: UserRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
        };

        let code = service.generate_random_code(6);
        assert_eq!(code.len(), 6);
        assert!(code.chars().all(|c| c.is_ascii_alphanumeric()));
        assert!(code.chars().all(|c| c.is_ascii_uppercase()));
    }

    #[test]
    fn test_code_format_validation() {
        let service = AntiPhishingService {
            user_repo: UserRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
        };

        assert!(service.is_valid_code_format("ABC123"));
        assert!(service.is_valid_code_format("XYZ789"));
        assert!(!service.is_valid_code_format("abc123")); // lowercase
        assert!(!service.is_valid_code_format("ABC12")); // too short
        assert!(!service.is_valid_code_format("ABC1234")); // too long
        assert!(!service.is_valid_code_format("ABC-123")); // special char
    }

    #[test]
    fn test_format_code_for_display() {
        let service = AntiPhishingService {
            user_repo: UserRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
        };

        let formatted = service.format_code_for_display("ABC123");
        assert!(formatted.contains("ABC123"));
        assert!(formatted.contains("🔒"));
    }

    #[test]
    fn test_generate_email_html() {
        let service = AntiPhishingService {
            user_repo: UserRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
        };

        let html = service.generate_email_html("ABC123");
        assert!(html.contains("ABC123"));
        assert!(html.contains("Security Code"));
        assert!(html.contains("phishing"));
    }

    #[test]
    fn test_code_uniqueness() {
        let service = AntiPhishingService {
            user_repo: UserRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
        };

        let code1 = service.generate_random_code(6);
        let code2 = service.generate_random_code(6);
        
        // Codes should be different (very high probability)
        // Note: There's a tiny chance they could be the same, but it's negligible
        assert_ne!(code1, code2);
    }
}
