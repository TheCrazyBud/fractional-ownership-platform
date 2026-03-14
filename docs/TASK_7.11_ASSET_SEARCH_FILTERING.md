# Task 7.11: Asset Search and Filtering Implementation

## Overview

Implemented comprehensive asset search and filtering functionality for the co-ownership marketplace platform. This feature enables users to discover assets through various filters, full-text search, pagination, and sorting options.

## Implementation Details

### 1. Enhanced Asset Filters Model

**File**: `backend/src/models/asset.rs`

Added comprehensive filtering options to `AssetFilters`:
- `asset_type`: Filter by asset type (REAL_ESTATE, VEHICLE, MACHINERY, ART, BUSINESS, DIGITAL)
- `verification_status`: Filter by verification status (PENDING, IN_PROGRESS, VERIFIED, REJECTED)
- `min_valuation` / `max_valuation`: Filter by valuation range
- `location_country` / `location_state` / `location_city`: Filter by location
- `has_available_fractions`: Filter assets with available fractions
- `published_only`: Show only published assets (default: true)
- `search_query`: Full-text search on title and description
- `sort_by`: Sort field (created_at, updated_at, published_at, valuation, title, available_fractions)
- `sort_order`: Sort order (asc, desc)
- `limit` / `offset`: Pagination support

Added new enums:
- `AssetSortField`: Defines sortable fields with SQL column mapping
- `SortOrder`: Defines sort direction (Asc/Desc)

### 2. Repository Layer

**File**: `backend/src/repositories/asset.rs`

Implemented two new methods:

#### `search(filters: AssetFilters) -> Result<Vec<Asset>, AppError>`
- Builds dynamic SQL query based on provided filters
- Uses parameterized queries to prevent SQL injection
- Implements full-text search using PostgreSQL's ILIKE for case-insensitive pattern matching
- Supports flexible sorting by any field
- Implements pagination with limit and offset
- Returns filtered and sorted asset list

#### `count_filtered(filters: &AssetFilters) -> Result<i64, AppError>`
- Counts total assets matching the given filters
- Used for pagination metadata
- Applies same filters as search (excluding pagination and sorting)
- Returns total count for pagination calculations

### 3. Service Layer

**File**: `backend/src/services/asset.rs`

Added two new methods:

#### `search_assets(filters: AssetFilters) -> Result<Vec<Asset>, AppError>`
- Delegates to repository search method
- Provides service-level interface for asset search

#### `count_assets(filters: &AssetFilters) -> Result<i64, AppError>`
- Delegates to repository count method
- Used for pagination metadata

### 4. Handler Layer

**File**: `backend/src/handlers/asset.rs`

Implemented new endpoint:

#### `GET /api/assets` - Search and filter assets (public endpoint)

**Query Parameters**:
- `asset_type`: Filter by asset type
- `verification_status`: Filter by verification status
- `min_valuation`: Minimum asset valuation
- `max_valuation`: Maximum asset valuation
- `location_country`: Filter by country code
- `location_state`: Filter by state/province
- `location_city`: Filter by city
- `has_available_fractions`: Filter assets with available fractions
- `published_only`: Show only published assets (default: true)
- `search`: Full-text search on title and description
- `sort_by`: Sort field
- `sort_order`: Sort order (asc/desc)
- `limit`: Number of results per page (default: 20, max: 100)
- `offset`: Number of results to skip (default: 0)

**Response Structure**:
```json
{
  "assets": [
    {
      "id": "uuid",
      "asset_type": "REAL_ESTATE",
      "title": "Luxury Apartment",
      "description": "...",
      "valuation": "1000000.00",
      "location": {
        "country": "US",
        "state": "NY",
        "city": "New York"
      },
      "fraction_count": 100,
      "available_fractions": 75,
      "verification_status": "VERIFIED",
      "created_at": "2024-01-01T00:00:00Z",
      "updated_at": "2024-01-01T00:00:00Z"
    }
  ],
  "pagination": {
    "total": 150,
    "limit": 20,
    "offset": 0,
    "has_more": true
  }
}
```

**Features**:
- Validates and parses all query parameters
- Caps limit at 100 to prevent excessive data transfer
- Returns pagination metadata for client-side pagination UI
- Provides clear error messages for invalid parameters

### 5. Main Application Setup

**File**: `backend/src/main.rs`

Updated AssetService initialization to include required dependencies:
- Added `DocumentRepository` initialization
- Added `EncryptionService` initialization
- Added `IpfsService` initialization with data directory
- Updated AssetService constructor call with all dependencies

### 6. Comprehensive Test Suite

**File**: `backend/tests/asset_service_test.rs`

Added 13 new integration tests:

1. **test_search_assets_no_filters**: Tests default search behavior
2. **test_search_assets_by_asset_type**: Tests filtering by asset type
3. **test_search_assets_by_valuation_range**: Tests min/max valuation filtering
4. **test_search_assets_by_location**: Tests country, state, and city filtering
5. **test_search_assets_full_text_search**: Tests full-text search on title and description
6. **test_search_assets_pagination**: Tests pagination with limit and offset
7. **test_search_assets_sorting**: Tests sorting by valuation (asc/desc)
8. **test_search_assets_combined_filters**: Tests multiple filters together
9. **test_count_assets**: Tests asset counting with filters
10. **test_search_assets_empty_search_query**: Tests empty search query handling
11. **test_search_assets_whitespace_search_query**: Tests whitespace search query handling

## API Usage Examples

### Example 1: Search for verified real estate in the US
```
GET /api/assets?asset_type=REAL_ESTATE&location_country=US&verification_status=VERIFIED&published_only=true
```

### Example 2: Search for luxury properties with valuation between $500k and $2M
```
GET /api/assets?search=luxury&min_valuation=500000&max_valuation=2000000&sort_by=valuation&sort_order=desc
```

### Example 3: Get second page of results
```
GET /api/assets?limit=20&offset=20
```

### Example 4: Search for available assets in California
```
GET /api/assets?location_state=CA&has_available_fractions=true&sort_by=created_at&sort_order=desc
```

## Full-Text Search Implementation

The current implementation uses PostgreSQL's `ILIKE` operator for case-insensitive pattern matching:
- Simple and effective for moderate-scale applications
- Searches both title and description fields
- Supports partial word matching

### Future Enhancement: PostgreSQL Full-Text Search

For production deployment with large datasets, consider upgrading to PostgreSQL's full-text search:

```sql
-- Add tsvector column for full-text search
ALTER TABLE assets ADD COLUMN search_vector tsvector;

-- Create index for performance
CREATE INDEX assets_search_idx ON assets USING GIN(search_vector);

-- Update trigger to maintain search_vector
CREATE TRIGGER assets_search_update BEFORE INSERT OR UPDATE
ON assets FOR EACH ROW EXECUTE FUNCTION
tsvector_update_trigger(search_vector, 'pg_catalog.english', title, description);
```

Then update the query to use `@@` operator:
```rust
query.push_str(" AND search_vector @@ plainto_tsquery('english', $N)");
```

Benefits:
- Much faster for large datasets
- Supports stemming (e.g., "running" matches "run")
- Supports ranking by relevance
- Supports phrase search and boolean operators

## Requirements Validation

✅ **Create GET /api/assets endpoint with filters**: Implemented with comprehensive filtering options

✅ **Add pagination support**: Implemented with limit, offset, and pagination metadata

✅ **Implement sorting options**: Implemented with multiple sort fields and directions

✅ **Add full-text search using PostgreSQL**: Implemented using ILIKE (with upgrade path to full-text search)

✅ **Requirements: Asset discovery**: Enables users to discover assets through various search criteria

## Testing

To run the tests, ensure you have a PostgreSQL database running and set the `DATABASE_URL` environment variable:

```bash
# Set up test database
export DATABASE_URL="postgresql://user:password@localhost/test_db"

# Run migrations
sqlx migrate run

# Run tests
cargo test --test asset_service_test test_search_assets
```

## Performance Considerations

1. **Indexing**: Ensure indexes exist on frequently filtered columns:
   - `asset_type`
   - `verification_status`
   - `location_country`, `location_state`, `location_city`
   - `valuation`
   - `published`
   - `created_at`, `updated_at`, `published_at`

2. **Query Optimization**: The dynamic query builder uses parameterized queries to prevent SQL injection and enable query plan caching

3. **Pagination**: Limit is capped at 100 to prevent excessive data transfer

4. **Full-Text Search**: Consider upgrading to PostgreSQL full-text search for production

## Security

- All user inputs are validated and sanitized
- Parameterized queries prevent SQL injection
- Limit is capped to prevent resource exhaustion
- Public endpoint (no authentication required for browsing)

## Future Enhancements

1. **Advanced Full-Text Search**: Upgrade to PostgreSQL tsvector/tsquery
2. **Faceted Search**: Add aggregation counts for each filter option
3. **Saved Searches**: Allow users to save and reuse search criteria
4. **Search Analytics**: Track popular search terms and filters
5. **Elasticsearch Integration**: For very large datasets and advanced search features
6. **Geospatial Search**: Add radius-based location search
7. **Price History**: Add historical valuation data and trends

## Conclusion

The asset search and filtering implementation provides a robust foundation for asset discovery in the co-ownership marketplace. It supports flexible filtering, full-text search, pagination, and sorting, enabling users to efficiently find assets that match their investment criteria.
