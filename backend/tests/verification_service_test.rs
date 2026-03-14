use co_ownership_marketplace::error::AppError;
use co_ownership_marketplace::models::asset::{Asset, AssetType, VerificationStatus};
use co_ownership_marketplace::models::verification::{
    CreateVerificationRequest, VerificationRequestStatus, VerificationType,
};
use co_ownership_marketplace::repositories::asset::AssetRepository;
use co_ownership_marketplace::repositories::verification::VerificationRepository;
use co_ownership_marketplace::services::verification::VerificationService;
use chrono::Utc;
use rust_decimal_macros::dec;
use sqlx::PgPool;
use uuid::Uuid;

/// Helper function to create a test asset
async fn create_test_asset(
    pool: &PgPool,
    asset_type: AssetType,
) -> Result<Asset, AppError> {
    let asset_repo = AssetRepository::new(pool.clone());
    asset_repo
        .create(
            asset_type,
            "Test Asset",
            Some("A test asset for verification"),
            dec!(1000000.00),
            Some("US"),
            Some("CA"),
            Some("San Francisco"),
            100,
        )
        .await
}

#[sqlx::test]
async fn test_initiate_verification_for_physical_asset(pool: PgPool) -> Result<(), AppError> {
    // Create a real estate asset
    let asset = create_test_asset(&pool, AssetType::RealEstate).await?;

    // Create verification service
    let verification_repo = VerificationRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let service = VerificationService::new(
        verification_repo,
        asset_repo.clone(),
        "TestProvider".to_string(),
    );

    // Initiate verification with document review (should be upgraded to full)
    let request = CreateVerificationRequest {
        asset_id: asset.id,
        verification_type: VerificationType::DocumentReview,
    };

    let verification = service.initiate_verification(request).await?;

    // Verify the verification request was created
    assert_eq!(verification.asset_id, asset.id);
    assert_eq!(verification.provider, "TestProvider");
    assert!(matches!(
        verification.status,
        VerificationRequestStatus::Pending
    ));
    // Physical assets should be upgraded to full verification
    assert!(matches!(
        verification.request_type,
        VerificationType::Full
    ));

    // Verify asset status was updated to IN_PROGRESS
    let updated_asset = asset_repo.find_by_id(asset.id).await?.unwrap();
    assert!(matches!(
        updated_asset.verification_status,
        VerificationStatus::InProgress
    ));

    Ok(())
}

#[sqlx::test]
async fn test_initiate_verification_for_digital_asset(pool: PgPool) -> Result<(), AppError> {
    // Create a digital asset
    let asset = create_test_asset(&pool, AssetType::Digital).await?;

    // Create verification service
    let verification_repo = VerificationRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let service = VerificationService::new(
        verification_repo,
        asset_repo,
        "TestProvider".to_string(),
    );

    // Initiate verification with document review
    let request = CreateVerificationRequest {
        asset_id: asset.id,
        verification_type: VerificationType::DocumentReview,
    };

    let verification = service.initiate_verification(request).await?;

    // Digital assets can use document review
    assert!(matches!(
        verification.request_type,
        VerificationType::DocumentReview
    ));

    Ok(())
}

#[sqlx::test]
async fn test_prevent_duplicate_verification(pool: PgPool) -> Result<(), AppError> {
    // Create an asset
    let asset = create_test_asset(&pool, AssetType::RealEstate).await?;

    // Create verification service
    let verification_repo = VerificationRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let service = VerificationService::new(
        verification_repo,
        asset_repo,
        "TestProvider".to_string(),
    );

    // Initiate first verification
    let request = CreateVerificationRequest {
        asset_id: asset.id,
        verification_type: VerificationType::Full,
    };
    service.initiate_verification(request.clone()).await?;

    // Try to initiate another verification (should fail)
    let result = service.initiate_verification(request).await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), AppError::ValidationError(_)));

    Ok(())
}

#[sqlx::test]
async fn test_submit_verification_to_provider(pool: PgPool) -> Result<(), AppError> {
    // Create an asset and initiate verification
    let asset = create_test_asset(&pool, AssetType::RealEstate).await?;

    let verification_repo = VerificationRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let service = VerificationService::new(
        verification_repo,
        asset_repo,
        "TestProvider".to_string(),
    );

    let request = CreateVerificationRequest {
        asset_id: asset.id,
        verification_type: VerificationType::Full,
    };
    let verification = service.initiate_verification(request).await?;

    // Submit to provider
    let submitted = service.submit_to_provider(verification.id).await?;

    // Verify status changed to SUBMITTED
    assert!(matches!(
        submitted.status,
        VerificationRequestStatus::Submitted
    ));
    assert!(submitted.provider_request_id.is_some());

    Ok(())
}

#[sqlx::test]
async fn test_check_verification_status_completion(pool: PgPool) -> Result<(), AppError> {
    // Create an asset and initiate verification
    let asset = create_test_asset(&pool, AssetType::RealEstate).await?;

    let verification_repo = VerificationRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let service = VerificationService::new(
        verification_repo,
        asset_repo.clone(),
        "TestProvider".to_string(),
    );

    let request = CreateVerificationRequest {
        asset_id: asset.id,
        verification_type: VerificationType::Full,
    };
    let verification = service.initiate_verification(request).await?;

    // Submit to provider
    let submitted = service.submit_to_provider(verification.id).await?;

    // Check status (should move to IN_PROGRESS)
    let in_progress = service.check_verification_status(submitted.id).await?;
    assert!(matches!(
        in_progress.status,
        VerificationRequestStatus::InProgress
    ));

    // Check status again (should complete)
    let completed = service.check_verification_status(in_progress.id).await?;
    assert!(matches!(
        completed.status,
        VerificationRequestStatus::Completed
    ));
    assert!(completed.verification_report_url.is_some());

    // Verify asset status was updated to VERIFIED
    let updated_asset = asset_repo.find_by_id(asset.id).await?.unwrap();
    assert!(matches!(
        updated_asset.verification_status,
        VerificationStatus::Verified
    ));

    Ok(())
}

#[sqlx::test]
async fn test_get_verification_report(pool: PgPool) -> Result<(), AppError> {
    // Create an asset and complete verification
    let asset = create_test_asset(&pool, AssetType::RealEstate).await?;

    let verification_repo = VerificationRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let service = VerificationService::new(
        verification_repo,
        asset_repo,
        "TestProvider".to_string(),
    );

    let request = CreateVerificationRequest {
        asset_id: asset.id,
        verification_type: VerificationType::Full,
    };
    let verification = service.initiate_verification(request).await?;
    service.submit_to_provider(verification.id).await?;
    service.check_verification_status(verification.id).await?;
    service.check_verification_status(verification.id).await?;

    // Get verification report
    let report = service.get_verification_report(asset.id).await?;
    assert!(report.is_some());

    let report = report.unwrap();
    assert_eq!(report.asset_id, asset.id);
    assert_eq!(report.provider, "TestProvider");
    assert!(!report.report_url.is_empty());

    Ok(())
}

#[sqlx::test]
async fn test_cancel_verification(pool: PgPool) -> Result<(), AppError> {
    // Create an asset and initiate verification
    let asset = create_test_asset(&pool, AssetType::RealEstate).await?;

    let verification_repo = VerificationRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let service = VerificationService::new(
        verification_repo,
        asset_repo.clone(),
        "TestProvider".to_string(),
    );

    let request = CreateVerificationRequest {
        asset_id: asset.id,
        verification_type: VerificationType::Full,
    };
    let verification = service.initiate_verification(request).await?;

    // Cancel verification
    let cancelled = service.cancel_verification(verification.id).await?;
    assert!(matches!(
        cancelled.status,
        VerificationRequestStatus::Cancelled
    ));

    // Verify asset status was updated back to PENDING
    let updated_asset = asset_repo.find_by_id(asset.id).await?.unwrap();
    assert!(matches!(
        updated_asset.verification_status,
        VerificationStatus::Pending
    ));

    Ok(())
}

#[sqlx::test]
async fn test_cannot_cancel_completed_verification(pool: PgPool) -> Result<(), AppError> {
    // Create an asset and complete verification
    let asset = create_test_asset(&pool, AssetType::RealEstate).await?;

    let verification_repo = VerificationRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let service = VerificationService::new(
        verification_repo,
        asset_repo,
        "TestProvider".to_string(),
    );

    let request = CreateVerificationRequest {
        asset_id: asset.id,
        verification_type: VerificationType::Full,
    };
    let verification = service.initiate_verification(request).await?;
    service.submit_to_provider(verification.id).await?;
    service.check_verification_status(verification.id).await?;
    let completed = service.check_verification_status(verification.id).await?;

    // Try to cancel completed verification (should fail)
    let result = service.cancel_verification(completed.id).await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), AppError::ValidationError(_)));

    Ok(())
}

#[sqlx::test]
async fn test_get_asset_verifications(pool: PgPool) -> Result<(), AppError> {
    // Create an asset
    let asset = create_test_asset(&pool, AssetType::RealEstate).await?;

    let verification_repo = VerificationRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let service = VerificationService::new(
        verification_repo,
        asset_repo,
        "TestProvider".to_string(),
    );

    // Initiate and cancel first verification
    let request = CreateVerificationRequest {
        asset_id: asset.id,
        verification_type: VerificationType::Full,
    };
    let first = service.initiate_verification(request.clone()).await?;
    service.cancel_verification(first.id).await?;

    // Initiate second verification
    let second = service.initiate_verification(request).await?;

    // Get all verifications for asset
    let verifications = service.get_asset_verifications(asset.id).await?;
    assert_eq!(verifications.len(), 2);

    // Verify they are ordered by requested_at DESC
    assert_eq!(verifications[0].id, second.id);
    assert_eq!(verifications[1].id, first.id);

    Ok(())
}
