use backend::error::AppError;
use backend::models::asset::{AssetType, CreateAssetRequest, Location};
use backend::models::spv::{CreateSpvRequest, SpvEntityType, SpvStatus, UpdateSpvRequest};
use backend::repositories::asset::AssetRepository;
use backend::repositories::spv::SpvRepository;
use backend::services::asset::AssetService;
use backend::services::encryption::EncryptionService;
use backend::services::ipfs::IpfsService;
use backend::services::spv::{LegalServiceProvider, SpvService};
use backend::repositories::document::DocumentRepository;
use rust_decimal_macros::dec;
use sqlx::PgPool;
use std::env;
use tempfile::TempDir;
use uuid::Uuid;

/// Helper function to get database URL from environment
fn get_database_url() -> String {
    env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://postgres:postgres@localhost:5432/co_ownership_test".to_string()
    })
}

/// Helper function to create test database pool
async fn create_test_pool() -> PgPool {
    let database_url = get_database_url();
    PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to test database")
}

/// Helper function to create test asset
async fn create_test_asset(pool: &PgPool) -> Uuid {
    let asset_repo = AssetRepository::new(pool.clone());
    let document_repo = DocumentRepository::new(pool.clone());
    let encryption_service = EncryptionService::new();
    let temp_dir = TempDir::new().unwrap();
    let ipfs_service = IpfsService::new(temp_dir.path().to_path_buf());
    let asset_service = AssetService::new(
        asset_repo,
        document_repo,
        encryption_service,
        ipfs_service,
    );

    let request = CreateAssetRequest {
        asset_type: AssetType::RealEstate,
        title: "Test Property for SPV".to_string(),
        description: "A test property for SPV creation".to_string(),
        valuation: dec!(1000000.00),
        location: Location {
            country: Some("US".to_string()),
            state: Some("DE".to_string()),
            city: Some("Wilmington".to_string()),
        },
        fraction_count: 100,
    };

    let asset = asset_service
        .create_asset_listing(request)
        .await
        .expect("Failed to create test asset");

    asset.id
}

#[tokio::test]
async fn test_create_spv_success() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;

    let spv_repo = SpvRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let spv_service = SpvService::new(spv_repo, asset_repo);

    let request = CreateSpvRequest {
        asset_id,
        entity_name: "Test Property SPV LLC".to_string(),
        entity_type: SpvEntityType::Llc,
        jurisdiction: "Delaware".to_string(),
        legal_address: Some("123 Main St, Wilmington, DE 19801".to_string()),
    };

    let result = spv_service.create_spv(request).await;
    assert!(result.is_ok());

    let spv = result.unwrap();
    assert_eq!(spv.asset_id, asset_id);
    assert_eq!(spv.entity_name, "Test Property SPV LLC");
    assert_eq!(spv.jurisdiction, "Delaware");
    assert!(matches!(spv.status, SpvStatus::Pending));
}

#[tokio::test]
async fn test_create_spv_with_legal_provider() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;

    let spv_repo = SpvRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let legal_provider = LegalServiceProvider::new(
        "test-api-key".to_string(),
        "https://api.example.com".to_string(),
    );
    let spv_service = SpvService::with_legal_provider(spv_repo, asset_repo, legal_provider);

    let request = CreateSpvRequest {
        asset_id,
        entity_name: "Test Property SPV LLC".to_string(),
        entity_type: SpvEntityType::Llc,
        jurisdiction: "Delaware".to_string(),
        legal_address: Some("123 Main St, Wilmington, DE 19801".to_string()),
    };

    let result = spv_service.create_spv(request).await;
    assert!(result.is_ok());

    let spv = result.unwrap();
    assert_eq!(spv.asset_id, asset_id);
    assert!(matches!(spv.status, SpvStatus::InFormation));
    assert!(spv.provider_id.is_some());
    assert!(spv.provider_reference.is_some());
}

#[tokio::test]
async fn test_create_spv_asset_not_found() {
    let pool = create_test_pool().await;

    let spv_repo = SpvRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let spv_service = SpvService::new(spv_repo, asset_repo);

    let request = CreateSpvRequest {
        asset_id: Uuid::new_v4(), // Non-existent asset
        entity_name: "Test Property SPV LLC".to_string(),
        entity_type: SpvEntityType::Llc,
        jurisdiction: "Delaware".to_string(),
        legal_address: Some("123 Main St, Wilmington, DE 19801".to_string()),
    };

    let result = spv_service.create_spv(request).await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), AppError::NotFound(_)));
}

#[tokio::test]
async fn test_create_spv_empty_entity_name() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;

    let spv_repo = SpvRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let spv_service = SpvService::new(spv_repo, asset_repo);

    let request = CreateSpvRequest {
        asset_id,
        entity_name: "".to_string(),
        entity_type: SpvEntityType::Llc,
        jurisdiction: "Delaware".to_string(),
        legal_address: Some("123 Main St, Wilmington, DE 19801".to_string()),
    };

    let result = spv_service.create_spv(request).await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), AppError::ValidationError(_)));
}

#[tokio::test]
async fn test_create_spv_empty_jurisdiction() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;

    let spv_repo = SpvRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let spv_service = SpvService::new(spv_repo, asset_repo);

    let request = CreateSpvRequest {
        asset_id,
        entity_name: "Test Property SPV LLC".to_string(),
        entity_type: SpvEntityType::Llc,
        jurisdiction: "".to_string(),
        legal_address: Some("123 Main St, Wilmington, DE 19801".to_string()),
    };

    let result = spv_service.create_spv(request).await;
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), AppError::ValidationError(_)));
}

#[tokio::test]
async fn test_create_spv_duplicate() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;

    let spv_repo = SpvRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let spv_service = SpvService::new(spv_repo, asset_repo);

    let request = CreateSpvRequest {
        asset_id,
        entity_name: "Test Property SPV LLC".to_string(),
        entity_type: SpvEntityType::Llc,
        jurisdiction: "Delaware".to_string(),
        legal_address: Some("123 Main St, Wilmington, DE 19801".to_string()),
    };

    // Create first SPV
    let result1 = spv_service.create_spv(request.clone()).await;
    assert!(result1.is_ok());

    // Try to create second SPV for same asset
    let result2 = spv_service.create_spv(request).await;
    assert!(result2.is_err());
    assert!(matches!(result2.unwrap_err(), AppError::ValidationError(_)));
}

#[tokio::test]
async fn test_get_spv_by_id() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;

    let spv_repo = SpvRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let spv_service = SpvService::new(spv_repo, asset_repo);

    let request = CreateSpvRequest {
        asset_id,
        entity_name: "Test Property SPV LLC".to_string(),
        entity_type: SpvEntityType::Llc,
        jurisdiction: "Delaware".to_string(),
        legal_address: Some("123 Main St, Wilmington, DE 19801".to_string()),
    };

    let created_spv = spv_service.create_spv(request).await.unwrap();

    let result = spv_service.get_spv(created_spv.id).await;
    assert!(result.is_ok());

    let spv = result.unwrap();
    assert_eq!(spv.id, created_spv.id);
    assert_eq!(spv.entity_name, "Test Property SPV LLC");
}

#[tokio::test]
async fn test_get_spv_by_asset() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;

    let spv_repo = SpvRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let spv_service = SpvService::new(spv_repo, asset_repo);

    let request = CreateSpvRequest {
        asset_id,
        entity_name: "Test Property SPV LLC".to_string(),
        entity_type: SpvEntityType::Llc,
        jurisdiction: "Delaware".to_string(),
        legal_address: Some("123 Main St, Wilmington, DE 19801".to_string()),
    };

    let created_spv = spv_service.create_spv(request).await.unwrap();

    let result = spv_service.get_spv_by_asset(asset_id).await;
    assert!(result.is_ok());

    let spv = result.unwrap();
    assert!(spv.is_some());
    assert_eq!(spv.unwrap().id, created_spv.id);
}

#[tokio::test]
async fn test_update_spv() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;

    let spv_repo = SpvRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let spv_service = SpvService::new(spv_repo, asset_repo);

    let request = CreateSpvRequest {
        asset_id,
        entity_name: "Test Property SPV LLC".to_string(),
        entity_type: SpvEntityType::Llc,
        jurisdiction: "Delaware".to_string(),
        legal_address: Some("123 Main St, Wilmington, DE 19801".to_string()),
    };

    let created_spv = spv_service.create_spv(request).await.unwrap();

    let update_request = UpdateSpvRequest {
        entity_name: Some("Updated SPV LLC".to_string()),
        registration_number: Some("12345678".to_string()),
        legal_address: Some("456 New St, Wilmington, DE 19801".to_string()),
        formation_date: None,
        status: Some(SpvStatus::Active),
        provider_reference: None,
    };

    let result = spv_service.update_spv(created_spv.id, update_request).await;
    assert!(result.is_ok());

    let updated_spv = result.unwrap();
    assert_eq!(updated_spv.entity_name, "Updated SPV LLC");
    assert_eq!(updated_spv.registration_number, Some("12345678".to_string()));
    assert!(matches!(updated_spv.status, SpvStatus::Active));
}

#[tokio::test]
async fn test_check_formation_status() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;

    let spv_repo = SpvRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let legal_provider = LegalServiceProvider::new(
        "test-api-key".to_string(),
        "https://api.example.com".to_string(),
    );
    let spv_service = SpvService::with_legal_provider(spv_repo, asset_repo, legal_provider);

    let request = CreateSpvRequest {
        asset_id,
        entity_name: "Test Property SPV LLC".to_string(),
        entity_type: SpvEntityType::Llc,
        jurisdiction: "Delaware".to_string(),
        legal_address: Some("123 Main St, Wilmington, DE 19801".to_string()),
    };

    let created_spv = spv_service.create_spv(request).await.unwrap();

    let result = spv_service.check_formation_status(created_spv.id).await;
    assert!(result.is_ok());

    let updated_spv = result.unwrap();
    assert_eq!(updated_spv.id, created_spv.id);
    // Status should remain IN_FORMATION based on mock provider response
    assert!(matches!(updated_spv.status, SpvStatus::InFormation));
}

#[tokio::test]
async fn test_list_spvs() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;

    let spv_repo = SpvRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let spv_service = SpvService::new(spv_repo, asset_repo);

    let request = CreateSpvRequest {
        asset_id,
        entity_name: "Test Property SPV LLC".to_string(),
        entity_type: SpvEntityType::Llc,
        jurisdiction: "Delaware".to_string(),
        legal_address: Some("123 Main St, Wilmington, DE 19801".to_string()),
    };

    let _created_spv = spv_service.create_spv(request).await.unwrap();

    let result = spv_service.list_spvs(10, 0).await;
    assert!(result.is_ok());

    let spvs = result.unwrap();
    assert!(!spvs.is_empty());
}

#[tokio::test]
async fn test_list_spvs_by_status() {
    let pool = create_test_pool().await;
    let asset_id = create_test_asset(&pool).await;

    let spv_repo = SpvRepository::new(pool.clone());
    let asset_repo = AssetRepository::new(pool.clone());
    let spv_service = SpvService::new(spv_repo, asset_repo);

    let request = CreateSpvRequest {
        asset_id,
        entity_name: "Test Property SPV LLC".to_string(),
        entity_type: SpvEntityType::Llc,
        jurisdiction: "Delaware".to_string(),
        legal_address: Some("123 Main St, Wilmington, DE 19801".to_string()),
    };

    let _created_spv = spv_service.create_spv(request).await.unwrap();

    let result = spv_service.list_spvs_by_status(SpvStatus::Pending).await;
    assert!(result.is_ok());

    let spvs = result.unwrap();
    assert!(!spvs.is_empty());
    assert!(spvs.iter().all(|s| matches!(s.status, SpvStatus::Pending)));
}
