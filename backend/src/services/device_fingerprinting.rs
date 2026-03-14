use crate::error::AppError;
use crate::models::risk_profile::*;
use crate::repositories::risk_profile::RiskProfileRepository;
use sha2::{Sha256, Digest};
use uuid::Uuid;

pub struct DeviceFingerprintingService {
    risk_repo: RiskProfileRepository,
}

impl DeviceFingerprintingService {
    pub fn new(risk_repo: RiskProfileRepository) -> Self {
        Self { risk_repo }
    }

    /// Register or update a device fingerprint for a user
    pub async fn register_device(
        &self,
        user_id: Uuid,
        fingerprint_data: &DeviceFingerprintData,
    ) -> Result<DeviceFingerprint, AppError> {
        // Generate hash from fingerprint data
        let fingerprint_hash = self.generate_fingerprint_hash(fingerprint_data);

        // Check if device already exists
        if let Some(existing) = self.risk_repo.get_device_fingerprint(&fingerprint_hash).await? {
            // Update last seen timestamp
            return self.risk_repo.update_device_last_seen(&fingerprint_hash).await;
        }

        // Create new device fingerprint
        let create = CreateDeviceFingerprint {
            user_id,
            fingerprint_hash,
            device_type: fingerprint_data.device_type.clone(),
            browser: fingerprint_data.browser.clone(),
            os: fingerprint_data.os.clone(),
        };

        self.risk_repo.create_device_fingerprint(create).await
    }

    /// Generate a unique hash from device fingerprint data
    fn generate_fingerprint_hash(&self, data: &DeviceFingerprintData) -> String {
        let mut hasher = Sha256::new();
        
        // Combine all fingerprint components
        hasher.update(data.user_agent.as_bytes());
        hasher.update(data.screen_resolution.as_bytes());
        hasher.update(data.timezone.as_bytes());
        hasher.update(data.language.as_bytes());
        hasher.update(data.platform.as_bytes());
        
        if let Some(canvas) = &data.canvas_fingerprint {
            hasher.update(canvas.as_bytes());
        }
        
        if let Some(webgl) = &data.webgl_fingerprint {
            hasher.update(webgl.as_bytes());
        }
        
        if let Some(audio) = &data.audio_fingerprint {
            hasher.update(audio.as_bytes());
        }

        // Return hex-encoded hash
        format!("{:x}", hasher.finalize())
    }

    /// Verify if a device fingerprint matches a user's known devices
    pub async fn verify_device(
        &self,
        user_id: Uuid,
        fingerprint_data: &DeviceFingerprintData,
    ) -> Result<DeviceVerificationResult, AppError> {
        let fingerprint_hash = self.generate_fingerprint_hash(fingerprint_data);
        
        // Get user's known devices
        let devices = self.risk_repo.get_user_devices(user_id).await?;
        
        // Check if this device is known
        let is_known = devices.iter().any(|d| d.fingerprint_hash == fingerprint_hash);
        
        if is_known {
            // Update last seen
            self.risk_repo.update_device_last_seen(&fingerprint_hash).await?;
            
            // Check if device is trusted
            let is_trusted = devices.iter()
                .find(|d| d.fingerprint_hash == fingerprint_hash)
                .map(|d| d.is_trusted)
                .unwrap_or(false);
            
            Ok(DeviceVerificationResult {
                is_known: true,
                is_trusted,
                requires_verification: false,
                device_count: devices.len(),
            })
        } else {
            // New device detected
            Ok(DeviceVerificationResult {
                is_known: false,
                is_trusted: false,
                requires_verification: true,
                device_count: devices.len() + 1,
            })
        }
    }

    /// Mark a device as trusted
    pub async fn trust_device(
        &self,
        fingerprint_hash: &str,
    ) -> Result<DeviceFingerprint, AppError> {
        self.risk_repo.mark_device_trusted(fingerprint_hash, true).await
    }

    /// Mark a device as untrusted
    pub async fn untrust_device(
        &self,
        fingerprint_hash: &str,
    ) -> Result<DeviceFingerprint, AppError> {
        self.risk_repo.mark_device_trusted(fingerprint_hash, false).await
    }

    /// Get all devices for a user
    pub async fn get_user_devices(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<DeviceFingerprint>, AppError> {
        self.risk_repo.get_user_devices(user_id).await
    }

    /// Analyze device fingerprint for suspicious patterns
    pub async fn analyze_device_risk(
        &self,
        user_id: Uuid,
        fingerprint_data: &DeviceFingerprintData,
    ) -> Result<DeviceRiskAnalysis, AppError> {
        let devices = self.risk_repo.get_user_devices(user_id).await?;
        let device_count = devices.len();
        
        let mut risk_score = 0;
        let mut risk_factors = Vec::new();

        // Check device count (many devices = higher risk)
        if device_count > 5 {
            risk_score += 30;
            risk_factors.push("Multiple devices detected".to_string());
        } else if device_count > 3 {
            risk_score += 15;
            risk_factors.push("Several devices detected".to_string());
        }

        // Check for suspicious user agent
        if self.is_suspicious_user_agent(&fingerprint_data.user_agent) {
            risk_score += 25;
            risk_factors.push("Suspicious user agent detected".to_string());
        }

        // Check for headless browser indicators
        if self.is_headless_browser(fingerprint_data) {
            risk_score += 40;
            risk_factors.push("Headless browser detected".to_string());
        }

        // Check for automation tools
        if self.has_automation_indicators(fingerprint_data) {
            risk_score += 35;
            risk_factors.push("Automation tools detected".to_string());
        }

        let risk_level = if risk_score < 20 {
            "LOW"
        } else if risk_score < 50 {
            "MEDIUM"
        } else if risk_score < 75 {
            "HIGH"
        } else {
            "CRITICAL"
        };

        Ok(DeviceRiskAnalysis {
            risk_score,
            risk_level: risk_level.to_string(),
            risk_factors,
            device_count,
        })
    }

    /// Check if user agent is suspicious
    fn is_suspicious_user_agent(&self, user_agent: &str) -> bool {
        let suspicious_patterns = [
            "bot", "crawler", "spider", "scraper", "curl", "wget",
            "python", "java", "perl", "ruby", "go-http-client"
        ];

        let ua_lower = user_agent.to_lowercase();
        suspicious_patterns.iter().any(|pattern| ua_lower.contains(pattern))
    }

    /// Check for headless browser indicators
    fn is_headless_browser(&self, data: &DeviceFingerprintData) -> bool {
        // Headless browsers often lack canvas/webgl fingerprints
        data.canvas_fingerprint.is_none() && data.webgl_fingerprint.is_none()
    }

    /// Check for automation tool indicators
    fn has_automation_indicators(&self, data: &DeviceFingerprintData) -> bool {
        let ua_lower = data.user_agent.to_lowercase();
        
        // Check for common automation tools
        let automation_patterns = [
            "selenium", "puppeteer", "playwright", "webdriver",
            "phantom", "headless", "automation"
        ];

        automation_patterns.iter().any(|pattern| ua_lower.contains(pattern))
    }
}

/// Device fingerprint data collected from client
#[derive(Debug, Clone)]
pub struct DeviceFingerprintData {
    pub user_agent: String,
    pub screen_resolution: String,
    pub timezone: String,
    pub language: String,
    pub platform: String,
    pub device_type: Option<String>,
    pub browser: Option<String>,
    pub os: Option<String>,
    pub canvas_fingerprint: Option<String>,
    pub webgl_fingerprint: Option<String>,
    pub audio_fingerprint: Option<String>,
}

/// Result of device verification
#[derive(Debug, Clone)]
pub struct DeviceVerificationResult {
    pub is_known: bool,
    pub is_trusted: bool,
    pub requires_verification: bool,
    pub device_count: usize,
}

/// Device risk analysis result
#[derive(Debug, Clone)]
pub struct DeviceRiskAnalysis {
    pub risk_score: i32,
    pub risk_level: String,
    pub risk_factors: Vec<String>,
    pub device_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_suspicious_user_agent_detection() {
        let service = DeviceFingerprintingService {
            risk_repo: RiskProfileRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
        };

        assert!(service.is_suspicious_user_agent("Mozilla/5.0 (compatible; Googlebot/2.1)"));
        assert!(service.is_suspicious_user_agent("curl/7.64.1"));
        assert!(service.is_suspicious_user_agent("python-requests/2.25.1"));
        assert!(!service.is_suspicious_user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/91.0"));
    }

    #[test]
    fn test_automation_detection() {
        let service = DeviceFingerprintingService {
            risk_repo: RiskProfileRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
        };

        let data = DeviceFingerprintData {
            user_agent: "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 HeadlessChrome/91.0".to_string(),
            screen_resolution: "1920x1080".to_string(),
            timezone: "UTC".to_string(),
            language: "en-US".to_string(),
            platform: "Linux".to_string(),
            device_type: None,
            browser: None,
            os: None,
            canvas_fingerprint: None,
            webgl_fingerprint: None,
            audio_fingerprint: None,
        };

        assert!(service.has_automation_indicators(&data));
    }

    #[test]
    fn test_headless_browser_detection() {
        let service = DeviceFingerprintingService {
            risk_repo: RiskProfileRepository::new(sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap()),
        };

        let data = DeviceFingerprintData {
            user_agent: "Mozilla/5.0".to_string(),
            screen_resolution: "1920x1080".to_string(),
            timezone: "UTC".to_string(),
            language: "en-US".to_string(),
            platform: "Linux".to_string(),
            device_type: None,
            browser: None,
            os: None,
            canvas_fingerprint: None,
            webgl_fingerprint: None,
            audio_fingerprint: None,
        };

        assert!(service.is_headless_browser(&data));
    }
}
