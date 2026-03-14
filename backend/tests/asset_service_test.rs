use backend::error::AppError;
use backend::models::asset::{AssetType, CreateAssetRequest, Location};
use backend::repositories::asset::AssetRepository;
use backend::repositories::document::DocumentRepository;
use backend::services::asset::AssetService;
use backend::services::encryption::EncryptionService;
use backend::services::ipfs::IpfsService;
use rust_decimal_macros::dec;
use sqlx::postgres::PgPoolOptions;
use tempfile::TempDir;

async fn setup_test_db() -> sqlx::PgPool {
    dotenv::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set for integration tests");
    
    PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to test database")
}

fn create_test_service(pool: sqlx::PgPool) -> AssetService {
    let asset_repo = AssetRepository::new(pool.clone());
    let document_repo = DocumentRepository::new(pool);
    let encryption_service = EncryptionService::new();
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let ipfs_service = IpfsService::new(temp_dir.path().to_path_buf());
    
    AssetService::new(asset_repo, document_repo, encryption_service, ipfs_service)
}

fn create_valid_request() -> CreateAssetRequest {
    CreateAssetRequest {
        asset_type: AssetType::RealEstate,
        title: "Luxury Apartment in Manhattan".to_string(),
        description: "A beautiful 2-bedroom apartment with stunning city views".to_string(),
        valuation: dec!(1000000.00),
        location: Location {
            country: Some("US".to_string()),
            state: Some("NY".to_string()),
            city: Some("New York".to_string()),
        },
        fraction_count: 100,
    }
}

#[tokio::test]
async fn test_create_asset_listing_success() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    let request = create_valid_request();
    let result = asset_service.create_asset_listing(request).await;

    assert!(result.is_ok());
    let asset = result.unwrap();
    
    assert_eq!(asset.title, "Luxury Apartment in Manhattan");
    assert_eq!(asset.asset_type.to_string(), "REAL_ESTATE");
    assert_eq!(asset.valuation, dec!(1000000.00));
    assert_eq!(asset.fraction_count, 100);
    assert_eq!(asset.available_fractions, 100);
    assert_eq!(asset.verification_status.to_string(), "PENDING");
    assert_eq!(asset.location_country, Some("US".to_string()));
    assert_eq!(asset.location_state, Some("NY".to_string()));
    assert_eq!(asset.location_city, Some("New York".to_string()));
}

#[tokio::test]
async fn test_create_asset_listing_empty_title() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    let mut request = create_valid_request();
    request.title = "".to_string();
    
    let result = asset_service.create_asset_listing(request).await;

    assert!(result.is_err());
    match result.unwrap_err() {
        AppError::ValidationError(msg) => {
            assert!(msg.contains("Title"));
        }
        _ => panic!("Expected ValidationError"),
    }
}

#[tokio::test]
async fn test_create_asset_listing_whitespace_title() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    let mut request = create_valid_request();
    request.title = "   ".to_string();
    
    let result = asset_service.create_asset_listing(request).await;

    assert!(result.is_err());
    match result.unwrap_err() {
        AppError::ValidationError(msg) => {
            assert!(msg.contains("Title"));
        }
        _ => panic!("Expected ValidationError"),
    }
}

#[tokio::test]
async fn test_create_asset_listing_empty_description() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    let mut request = create_valid_request();
    request.description = "".to_string();
    
    let result = asset_service.create_asset_listing(request).await;

    assert!(result.is_err());
    match result.unwrap_err() {
        AppError::ValidationError(msg) => {
            assert!(msg.contains("Description"));
        }
        _ => panic!("Expected ValidationError"),
    }
}

#[tokio::test]
async fn test_create_asset_listing_missing_country() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    let mut request = create_valid_request();
    request.location.country = None;
    
    let result = asset_service.create_asset_listing(request).await;

    assert!(result.is_err());
    match result.unwrap_err() {
        AppError::ValidationError(msg) => {
            assert!(msg.contains("country"));
        }
        _ => panic!("Expected ValidationError"),
    }
}

#[tokio::test]
async fn test_create_asset_listing_empty_country() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    let mut request = create_valid_request();
    request.location.country = Some("".to_string());
    
    let result = asset_service.create_asset_listing(request).await;

    assert!(result.is_err());
    match result.unwrap_err() {
        AppError::ValidationError(msg) => {
            assert!(msg.contains("country"));
        }
        _ => panic!("Expected ValidationError"),
    }
}

#[tokio::test]
async fn test_create_asset_listing_zero_valuation() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    let mut request = create_valid_request();
    request.valuation = dec!(0.00);
    
    let result = asset_service.create_asset_listing(request).await;

    assert!(result.is_err());
    match result.unwrap_err() {
        AppError::ValidationError(msg) => {
            assert!(msg.contains("Valuation"));
        }
        _ => panic!("Expected ValidationError"),
    }
}

#[tokio::test]
async fn test_create_asset_listing_negative_valuation() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    let mut request = create_valid_request();
    request.valuation = dec!(-1000.00);
    
    let result = asset_service.create_asset_listing(request).await;

    assert!(result.is_err());
    match result.unwrap_err() {
        AppError::ValidationError(msg) => {
            assert!(msg.contains("Valuation"));
        }
        _ => panic!("Expected ValidationError"),
    }
}

#[tokio::test]
async fn test_create_asset_listing_zero_fraction_count() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    let mut request = create_valid_request();
    request.fraction_count = 0;
    
    let result = asset_service.create_asset_listing(request).await;

    assert!(result.is_err());
    match result.unwrap_err() {
        AppError::ValidationError(msg) => {
            assert!(msg.contains("Fraction count"));
        }
        _ => panic!("Expected ValidationError"),
    }
}

#[tokio::test]
async fn test_create_asset_listing_negative_fraction_count() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    let mut request = create_valid_request();
    request.fraction_count = -10;
    
    let result = asset_service.create_asset_listing(request).await;

    assert!(result.is_err());
    match result.unwrap_err() {
        AppError::ValidationError(msg) => {
            assert!(msg.contains("Fraction count"));
        }
        _ => panic!("Expected ValidationError"),
    }
}

#[tokio::test]
async fn test_create_asset_listing_various_asset_types() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    let asset_types = vec![
        AssetType::RealEstate,
        AssetType::Vehicle,
        AssetType::Machinery,
        AssetType::Art,
        AssetType::Business,
        AssetType::Digital,
    ];

    for asset_type in asset_types {
        let mut request = create_valid_request();
        request.asset_type = asset_type.clone();
        request.title = format!("Test {} Asset", asset_type.to_string());
        
        let result = asset_service.create_asset_listing(request).await;
        assert!(result.is_ok(), "Failed to create asset of type {:?}", asset_type);
    }
}

#[tokio::test]
async fn test_get_asset_success() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    // Create an asset first
    let request = create_valid_request();
    let created_asset = asset_service.create_asset_listing(request).await.unwrap();

    // Retrieve the asset
    let result = asset_service.get_asset(created_asset.id).await;
    assert!(result.is_ok());
    
    let retrieved_asset = result.unwrap();
    assert_eq!(retrieved_asset.id, created_asset.id);
    assert_eq!(retrieved_asset.title, created_asset.title);
}

#[tokio::test]
async fn test_get_asset_not_found() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    let non_existent_id = uuid::Uuid::new_v4();
    let result = asset_service.get_asset(non_existent_id).await;

    assert!(result.is_err());
    match result.unwrap_err() {
        AppError::NotFound(_) => {}
        _ => panic!("Expected NotFound error"),
    }
}

// ============================================================================
// Asset Search and Filtering Tests
// ============================================================================

#[tokio::test]
async fn test_search_assets_no_filters() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    // Create multiple assets
    for i in 1..=5 {
        let mut request = create_valid_request();
        request.title = format!("Test Asset {}", i);
        asset_service.create_asset_listing(request).await.unwrap();
    }

    // Search with default filters
    let filters = backend::models::asset::AssetFilters::default();
    let result = asset_service.search_assets(filters).await;

    assert!(result.is_ok());
    let assets = result.unwrap();
    // Default filters show only published assets, so we expect 0 since we haven't published any
    assert_eq!(assets.len(), 0);
}

#[tokio::test]
async fn test_search_assets_by_asset_type() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    // Create assets of different types
    let mut request1 = create_valid_request();
    request1.asset_type = AssetType::RealEstate;
    request1.title = "Real Estate Asset".to_string();
    asset_service.create_asset_listing(request1).await.unwrap();

    let mut request2 = create_valid_request();
    request2.asset_type = AssetType::Vehicle;
    request2.title = "Vehicle Asset".to_string();
    asset_service.create_asset_listing(request2).await.unwrap();

    // Search for real estate only
    let filters = backend::models::asset::AssetFilters {
        asset_type: Some(AssetType::RealEstate),
        published_only: Some(false), // Include unpublished
        ..Default::default()
    };
    let result = asset_service.search_assets(filters).await;

    assert!(result.is_ok());
    let assets = result.unwrap();
    assert!(assets.len() >= 1);
    assert!(assets.iter().all(|a| matches!(a.asset_type, AssetType::RealEstate)));
}

#[tokio::test]
async fn test_search_assets_by_valuation_range() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    // Create assets with different valuations
    let mut request1 = create_valid_request();
    request1.valuation = dec!(100000.00);
    request1.title = "Low Value Asset".to_string();
    asset_service.create_asset_listing(request1).await.unwrap();

    let mut request2 = create_valid_request();
    request2.valuation = dec!(500000.00);
    request2.title = "Mid Value Asset".to_string();
    asset_service.create_asset_listing(request2).await.unwrap();

    let mut request3 = create_valid_request();
    request3.valuation = dec!(2000000.00);
    request3.title = "High Value Asset".to_string();
    asset_service.create_asset_listing(request3).await.unwrap();

    // Search for assets between 200k and 1M
    let filters = backend::models::asset::AssetFilters {
        min_valuation: Some(dec!(200000.00)),
        max_valuation: Some(dec!(1000000.00)),
        published_only: Some(false),
        ..Default::default()
    };
    let result = asset_service.search_assets(filters).await;

    assert!(result.is_ok());
    let assets = result.unwrap();
    assert!(assets.len() >= 1);
    assert!(assets.iter().all(|a| a.valuation >= dec!(200000.00) && a.valuation <= dec!(1000000.00)));
}

#[tokio::test]
async fn test_search_assets_by_location() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    // Create assets in different locations
    let mut request1 = create_valid_request();
    request1.location.country = Some("US".to_string());
    request1.location.state = Some("CA".to_string());
    request1.title = "California Asset".to_string();
    asset_service.create_asset_listing(request1).await.unwrap();

    let mut request2 = create_valid_request();
    request2.location.country = Some("US".to_string());
    request2.location.state = Some("NY".to_string());
    request2.title = "New York Asset".to_string();
    asset_service.create_asset_listing(request2).await.unwrap();

    let mut request3 = create_valid_request();
    request3.location.country = Some("UK".to_string());
    request3.location.state = Some("London".to_string());
    request3.title = "London Asset".to_string();
    asset_service.create_asset_listing(request3).await.unwrap();

    // Search for US assets only
    let filters = backend::models::asset::AssetFilters {
        location_country: Some("US".to_string()),
        published_only: Some(false),
        ..Default::default()
    };
    let result = asset_service.search_assets(filters).await;

    assert!(result.is_ok());
    let assets = result.unwrap();
    assert!(assets.len() >= 2);
    assert!(assets.iter().all(|a| a.location_country == Some("US".to_string())));

    // Search for California assets only
    let filters = backend::models::asset::AssetFilters {
        location_country: Some("US".to_string()),
        location_state: Some("CA".to_string()),
        published_only: Some(false),
        ..Default::default()
    };
    let result = asset_service.search_assets(filters).await;

    assert!(result.is_ok());
    let assets = result.unwrap();
    assert!(assets.len() >= 1);
    assert!(assets.iter().all(|a| {
        a.location_country == Some("US".to_string()) && 
        a.location_state == Some("CA".to_string())
    }));
}

#[tokio::test]
async fn test_search_assets_full_text_search() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    // Create assets with different titles and descriptions
    let mut request1 = create_valid_request();
    request1.title = "Luxury Beachfront Villa".to_string();
    request1.description = "A stunning villa with ocean views".to_string();
    asset_service.create_asset_listing(request1).await.unwrap();

    let mut request2 = create_valid_request();
    request2.title = "Modern City Apartment".to_string();
    request2.description = "A luxury apartment in the heart of downtown".to_string();
    asset_service.create_asset_listing(request2).await.unwrap();

    let mut request3 = create_valid_request();
    request3.title = "Mountain Cabin Retreat".to_string();
    request3.description = "A cozy cabin in the mountains".to_string();
    asset_service.create_asset_listing(request3).await.unwrap();

    // Search for "luxury"
    let filters = backend::models::asset::AssetFilters {
        search_query: Some("luxury".to_string()),
        published_only: Some(false),
        ..Default::default()
    };
    let result = asset_service.search_assets(filters).await;

    assert!(result.is_ok());
    let assets = result.unwrap();
    assert!(assets.len() >= 2);
    assert!(assets.iter().all(|a| {
        a.title.to_lowercase().contains("luxury") || 
        a.description.as_ref().map(|d| d.to_lowercase().contains("luxury")).unwrap_or(false)
    }));

    // Search for "mountain"
    let filters = backend::models::asset::AssetFilters {
        search_query: Some("mountain".to_string()),
        published_only: Some(false),
        ..Default::default()
    };
    let result = asset_service.search_assets(filters).await;

    assert!(result.is_ok());
    let assets = result.unwrap();
    assert!(assets.len() >= 1);
    assert!(assets.iter().any(|a| a.title.contains("Mountain")));
}

#[tokio::test]
async fn test_search_assets_pagination() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    // Create 10 assets
    for i in 1..=10 {
        let mut request = create_valid_request();
        request.title = format!("Pagination Test Asset {}", i);
        asset_service.create_asset_listing(request).await.unwrap();
    }

    // Get first page (5 items)
    let filters = backend::models::asset::AssetFilters {
        published_only: Some(false),
        limit: Some(5),
        offset: Some(0),
        ..Default::default()
    };
    let result = asset_service.search_assets(filters).await;

    assert!(result.is_ok());
    let page1 = result.unwrap();
    assert_eq!(page1.len(), 5);

    // Get second page (5 items)
    let filters = backend::models::asset::AssetFilters {
        published_only: Some(false),
        limit: Some(5),
        offset: Some(5),
        ..Default::default()
    };
    let result = asset_service.search_assets(filters).await;

    assert!(result.is_ok());
    let page2 = result.unwrap();
    assert_eq!(page2.len(), 5);

    // Ensure pages don't overlap
    let page1_ids: Vec<_> = page1.iter().map(|a| a.id).collect();
    let page2_ids: Vec<_> = page2.iter().map(|a| a.id).collect();
    assert!(page1_ids.iter().all(|id| !page2_ids.contains(id)));
}

#[tokio::test]
async fn test_search_assets_sorting() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    // Create assets with different valuations
    let mut request1 = create_valid_request();
    request1.valuation = dec!(500000.00);
    request1.title = "Mid Value".to_string();
    asset_service.create_asset_listing(request1).await.unwrap();

    let mut request2 = create_valid_request();
    request2.valuation = dec!(100000.00);
    request2.title = "Low Value".to_string();
    asset_service.create_asset_listing(request2).await.unwrap();

    let mut request3 = create_valid_request();
    request3.valuation = dec!(1000000.00);
    request3.title = "High Value".to_string();
    asset_service.create_asset_listing(request3).await.unwrap();

    // Sort by valuation ascending
    let filters = backend::models::asset::AssetFilters {
        published_only: Some(false),
        sort_by: Some(backend::models::asset::AssetSortField::Valuation),
        sort_order: Some(backend::models::asset::SortOrder::Asc),
        ..Default::default()
    };
    let result = asset_service.search_assets(filters).await;

    assert!(result.is_ok());
    let assets = result.unwrap();
    assert!(assets.len() >= 3);
    
    // Check that valuations are in ascending order
    for i in 0..assets.len() - 1 {
        assert!(assets[i].valuation <= assets[i + 1].valuation);
    }

    // Sort by valuation descending
    let filters = backend::models::asset::AssetFilters {
        published_only: Some(false),
        sort_by: Some(backend::models::asset::AssetSortField::Valuation),
        sort_order: Some(backend::models::asset::SortOrder::Desc),
        ..Default::default()
    };
    let result = asset_service.search_assets(filters).await;

    assert!(result.is_ok());
    let assets = result.unwrap();
    assert!(assets.len() >= 3);
    
    // Check that valuations are in descending order
    for i in 0..assets.len() - 1 {
        assert!(assets[i].valuation >= assets[i + 1].valuation);
    }
}

#[tokio::test]
async fn test_search_assets_combined_filters() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    // Create various assets
    let mut request1 = create_valid_request();
    request1.asset_type = AssetType::RealEstate;
    request1.valuation = dec!(500000.00);
    request1.location.country = Some("US".to_string());
    request1.title = "Luxury US Real Estate".to_string();
    asset_service.create_asset_listing(request1).await.unwrap();

    let mut request2 = create_valid_request();
    request2.asset_type = AssetType::Vehicle;
    request2.valuation = dec!(150000.00);
    request2.location.country = Some("US".to_string());
    request2.title = "Luxury US Vehicle".to_string();
    asset_service.create_asset_listing(request2).await.unwrap();

    let mut request3 = create_valid_request();
    request3.asset_type = AssetType::RealEstate;
    request3.valuation = dec!(300000.00);
    request3.location.country = Some("UK".to_string());
    request3.title = "UK Real Estate".to_string();
    asset_service.create_asset_listing(request3).await.unwrap();

    // Search with multiple filters: Real Estate, US, valuation > 200k, contains "luxury"
    let filters = backend::models::asset::AssetFilters {
        asset_type: Some(AssetType::RealEstate),
        location_country: Some("US".to_string()),
        min_valuation: Some(dec!(200000.00)),
        search_query: Some("luxury".to_string()),
        published_only: Some(false),
        ..Default::default()
    };
    let result = asset_service.search_assets(filters).await;

    assert!(result.is_ok());
    let assets = result.unwrap();
    assert!(assets.len() >= 1);
    
    // Verify all filters are applied
    for asset in assets {
        assert!(matches!(asset.asset_type, AssetType::RealEstate));
        assert_eq!(asset.location_country, Some("US".to_string()));
        assert!(asset.valuation >= dec!(200000.00));
        assert!(asset.title.to_lowercase().contains("luxury"));
    }
}

#[tokio::test]
async fn test_count_assets() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    // Create 5 real estate assets and 3 vehicle assets
    for i in 1..=5 {
        let mut request = create_valid_request();
        request.asset_type = AssetType::RealEstate;
        request.title = format!("Real Estate {}", i);
        asset_service.create_asset_listing(request).await.unwrap();
    }

    for i in 1..=3 {
        let mut request = create_valid_request();
        request.asset_type = AssetType::Vehicle;
        request.title = format!("Vehicle {}", i);
        asset_service.create_asset_listing(request).await.unwrap();
    }

    // Count all assets
    let filters = backend::models::asset::AssetFilters {
        published_only: Some(false),
        ..Default::default()
    };
    let result = asset_service.count_assets(&filters).await;

    assert!(result.is_ok());
    let count = result.unwrap();
    assert!(count >= 8);

    // Count only real estate
    let filters = backend::models::asset::AssetFilters {
        asset_type: Some(AssetType::RealEstate),
        published_only: Some(false),
        ..Default::default()
    };
    let result = asset_service.count_assets(&filters).await;

    assert!(result.is_ok());
    let count = result.unwrap();
    assert!(count >= 5);

    // Count only vehicles
    let filters = backend::models::asset::AssetFilters {
        asset_type: Some(AssetType::Vehicle),
        published_only: Some(false),
        ..Default::default()
    };
    let result = asset_service.count_assets(&filters).await;

    assert!(result.is_ok());
    let count = result.unwrap();
    assert!(count >= 3);
}

#[tokio::test]
async fn test_search_assets_empty_search_query() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    // Create an asset
    let request = create_valid_request();
    asset_service.create_asset_listing(request).await.unwrap();

    // Search with empty query (should be ignored)
    let filters = backend::models::asset::AssetFilters {
        search_query: Some("".to_string()),
        published_only: Some(false),
        ..Default::default()
    };
    let result = asset_service.search_assets(filters).await;

    assert!(result.is_ok());
    let assets = result.unwrap();
    assert!(assets.len() >= 1);
}

#[tokio::test]
async fn test_search_assets_whitespace_search_query() {
    let pool = setup_test_db().await;
    let asset_service = create_test_service(pool);

    // Create an asset
    let request = create_valid_request();
    asset_service.create_asset_listing(request).await.unwrap();

    // Search with whitespace query (should be ignored)
    let filters = backend::models::asset::AssetFilters {
        search_query: Some("   ".to_string()),
        published_only: Some(false),
        ..Default::default()
    };
    let result = asset_service.search_assets(filters).await;

    assert!(result.is_ok());
    let assets = result.unwrap();
    assert!(assets.len() >= 1);
}

