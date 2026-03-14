use super::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kyc_status_constants() {
        assert_eq!(KYC_STATUS_PENDING, "PENDING");
        assert_eq!(KYC_STATUS_APPROVED, "APPROVED");
        assert_eq!(KYC_STATUS_REJECTED, "REJECTED");
    }

    #[test]
    fn test_aml_risk_level_constants() {
        assert_eq!(RISK_LEVEL_LOW, "LOW");
        assert_eq!(RISK_LEVEL_MEDIUM, "MEDIUM");
        assert_eq!(RISK_LEVEL_HIGH, "HIGH");
        assert_eq!(RISK_LEVEL_SEVERE, "SEVERE");
    }

    #[test]
    fn test_sumsub_api_url() {
        assert_eq!(SUMSUB_API_URL, "https://api.sumsub.com");
    }

    #[test]
    fn test_chainalysis_api_url() {
        assert_eq!(CHAINALYSIS_API_URL, "https://api.chainalysis.com");
    }

    // Note: Integration tests with actual Sumsub and Chainalysis API calls
    // should be done in a separate integration test suite with proper test credentials
}
