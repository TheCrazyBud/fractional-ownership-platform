# Task 7.8: SPV Creation Coordination

## Overview

This task implements the SPV (Special Purpose Vehicle) creation coordination functionality for the Co-Ownership Marketplace Platform. SPVs are legal entities that hold real-world asset ownership and bridge on-chain ownership tokens with real-world legal structures.

## Requirements

**Requirement 1.5**: Platform SHALL create an SPV legal structure mapped to the Asset

## Implementation

### Components Created

#### 1. SPV Model (`backend/src/models/spv.rs`)

Defines the data structures for SPV entities:

- **Spv**: Main SPV entity with fields for entity details, status, and provider information
- **SpvEntityType**: Enum for entity types (LLC, Corporation, Trust, Partnership, Other)
- **SpvStatus**: Enum for SPV lifecycle status (Pending, InFormation, Active, Suspended, Dissolved)
- **CreateSpvRequest**: Request structure for creating new SPVs
- **UpdateSpvRequest**: Request structure for updating SPV details
- **SpvProviderResponse**: Response structure from legal service providers

#### 2. SPV Repository (`backend/src/repositories/spv.rs`)

Database access layer for SPV operations:

- `create()`: Create new SPV entity in database
- `find_by_id()`: Retrieve SPV by ID
- `find_by_asset_id()`: Retrieve SPV for a specific asset
- `update()`: Update SPV entity details
- `list()`: List all SPVs with pagination
- `list_by_status()`: List SPVs filtered by status
- `delete()`: Delete SPV entity

#### 3. SPV Service (`backend/src/services/spv.rs`)

Business logic layer for SPV management:

**LegalServiceProvider**: Mock client for legal service provider integration
- `submit_formation_request()`: Submit SPV formation to legal provider
- `check_formation_status()`: Check formation status with provider

**SpvService**: Main service for SPV operations
- `create_spv()`: Create SPV entity with full workflow
- `get_spv()`: Retrieve SPV by ID
- `get_spv_by_asset()`: Retrieve SPV for an asset
- `update_spv()`: Update SPV details
- `check_formation_status()`: Check and update formation status from provider
- `list_spvs()`: List SPVs with pagination
- `list_spvs_by_status()`: List SPVs by status

#### 4. SPV Handler (`backend/src/handlers/spv.rs`)

HTTP API endpoints for SPV operations:

- `POST /api/spvs`: Create new SPV entity
- `GET /api/spvs/{spv_id}`: Get SPV by ID
- `GET /api/assets/{asset_id}/spv`: Get SPV for an asset
- `PATCH /api/spvs/{spv_id}`: Update SPV entity
- `POST /api/spvs/{spv_id}/check-status`: Check formation status with provider
- `GET /api/spvs`: List all SPVs with pagination
- `GET /api/spvs/status/{status}`: List SPVs by status

#### 5. Database Migration (`migrations/20260127002000_create_spvs_table.sql`)

Creates the `spvs` table with:
- Entity information (name, type, jurisdiction)
- Registration details (number, address, formation date)
- Status tracking
- Legal provider integration fields
- Indexes for performance

### SPV Creation Workflow

1. **Validation**
   - Verify asset exists
   - Check if SPV already exists for asset (prevent duplicates)
   - Validate entity name and jurisdiction are not empty

2. **Database Creation**
   - Create SPV entity in database with PENDING status
   - Store entity details (name, type, jurisdiction, address)

3. **Legal Provider Integration** (if configured)
   - Submit formation request to legal service provider
   - Receive provider ID and reference number
   - Update SPV status to IN_FORMATION
   - Store provider details

4. **Asset Linking**
   - Update asset's `spv_entity_id` field
   - Link SPV to asset for easy retrieval

5. **Status Tracking**
   - SPV starts in PENDING status
   - Moves to IN_FORMATION when submitted to provider
   - Can be updated to ACTIVE when formation completes
   - Can be SUSPENDED or DISSOLVED as needed

### Legal Service Provider Integration

The implementation includes a mock `LegalServiceProvider` client that simulates integration with legal entity formation services like:
- Stripe Atlas
- Clerky
- LegalZoom
- Other entity formation services

In production, this would be replaced with actual HTTP API calls to the chosen provider.

**Mock Implementation Features:**
- Simulates formation request submission
- Returns provider ID and reference number
- Simulates status checking
- Provides estimated completion dates

**Production Integration Steps:**
1. Choose legal service provider
2. Obtain API credentials
3. Implement HTTP client using `reqwest`
4. Map provider responses to internal data structures
5. Handle provider-specific error cases
6. Implement webhook handlers for status updates

## Testing

### Unit Tests

The SPV model includes comprehensive unit tests for:
- Status checking methods (`is_active()`, `is_pending()`, `is_dissolved()`)
- Entity type display formatting
- Status display formatting

### Integration Tests

The test suite (`backend/tests/spv_service_test.rs`) includes:

1. **Successful SPV Creation**
   - Create SPV for valid asset
   - Verify SPV details stored correctly
   - Verify initial status is PENDING

2. **SPV Creation with Legal Provider**
   - Create SPV with provider integration
   - Verify provider details stored
   - Verify status updated to IN_FORMATION

3. **Validation Tests**
   - Asset not found error
   - Empty entity name validation
   - Empty jurisdiction validation
   - Duplicate SPV prevention

4. **Retrieval Tests**
   - Get SPV by ID
   - Get SPV by asset ID
   - List all SPVs with pagination
   - List SPVs by status

5. **Update Tests**
   - Update SPV entity details
   - Update registration number
   - Update status

6. **Provider Integration Tests**
   - Check formation status
   - Update status from provider response

### Running Tests

```bash
# Run all SPV tests
cargo test --test spv_service_test

# Run specific test
cargo test --test spv_service_test test_create_spv_success

# Run with output
cargo test --test spv_service_test -- --nocapture
```

## API Usage Examples

### Create SPV

```bash
curl -X POST http://localhost:8080/api/spvs \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer <token>" \
  -d '{
    "asset_id": "123e4567-e89b-12d3-a456-426614174000",
    "entity_name": "Property SPV LLC",
    "entity_type": "LLC",
    "jurisdiction": "Delaware",
    "legal_address": "123 Main St, Wilmington, DE 19801"
  }'
```

### Get SPV by Asset

```bash
curl http://localhost:8080/api/assets/123e4567-e89b-12d3-a456-426614174000/spv
```

### Update SPV

```bash
curl -X PATCH http://localhost:8080/api/spvs/456e7890-e89b-12d3-a456-426614174000 \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer <token>" \
  -d '{
    "registration_number": "12345678",
    "status": "ACTIVE"
  }'
```

### Check Formation Status

```bash
curl -X POST http://localhost:8080/api/spvs/456e7890-e89b-12d3-a456-426614174000/check-status \
  -H "Authorization: Bearer <token>"
```

### List SPVs by Status

```bash
curl http://localhost:8080/api/spvs/status/IN_FORMATION
```

## Database Schema

```sql
CREATE TABLE spvs (
    id UUID PRIMARY KEY,
    asset_id UUID NOT NULL REFERENCES assets(id),
    entity_name VARCHAR(500) NOT NULL,
    entity_type VARCHAR(50) NOT NULL,
    jurisdiction VARCHAR(255) NOT NULL,
    registration_number VARCHAR(255),
    legal_address TEXT,
    formation_date TIMESTAMP,
    status VARCHAR(50) NOT NULL DEFAULT 'PENDING',
    provider_id VARCHAR(255),
    provider_reference VARCHAR(255),
    created_at TIMESTAMP NOT NULL,
    updated_at TIMESTAMP NOT NULL
);
```

## Future Enhancements

1. **Real Legal Provider Integration**
   - Implement actual API clients for Stripe Atlas, Clerky, etc.
   - Add webhook handlers for status updates
   - Implement document upload to providers

2. **Compliance Integration**
   - Link SPV to compliance records
   - Track beneficial ownership information
   - Generate required regulatory filings

3. **Document Management**
   - Store formation documents
   - Track operating agreements
   - Manage member certificates

4. **Automated Status Updates**
   - Background job to check formation status
   - Automatic notifications on status changes
   - Integration with asset verification workflow

5. **Multi-Jurisdiction Support**
   - Jurisdiction-specific validation rules
   - Different entity types per jurisdiction
   - Localized legal requirements

6. **Cost Tracking**
   - Track formation costs
   - Annual maintenance fees
   - Registered agent fees

## Security Considerations

1. **Authentication**: All SPV creation and update endpoints require authentication
2. **Authorization**: Consider adding role-based access control for SPV management
3. **Data Validation**: All inputs are validated before database operations
4. **Provider Credentials**: API keys for legal providers should be stored securely in environment variables
5. **Audit Trail**: All SPV operations are logged with timestamps

## Compliance Notes

- SPVs are required for holding real-world assets in fractional ownership structures
- Each asset should have exactly one active SPV
- SPV formation must comply with jurisdiction-specific regulations
- Beneficial ownership information must be tracked for AML/KYC compliance
- SPV dissolution must be coordinated with asset liquidation

## Related Tasks

- Task 7.1: Asset Listing Creation (creates assets that need SPVs)
- Task 7.6: Asset Verification Workflow (verification before SPV creation)
- Task 19: Asset Exit and Liquidation (SPV dissolution)

## Completion Checklist

- [x] SPV model created with all required fields
- [x] SPV repository implemented with CRUD operations
- [x] SPV service implemented with business logic
- [x] Legal service provider mock client created
- [x] SPV handler with REST API endpoints
- [x] Database migration for spvs table
- [x] Module exports updated
- [x] Comprehensive test suite created
- [x] Documentation completed
- [ ] Integration tests passing
- [ ] API endpoints tested manually
- [ ] Database migration applied

## Notes

This implementation provides a solid foundation for SPV management with a clear path to production integration with real legal service providers. The mock provider allows for development and testing without external dependencies, while the architecture supports easy replacement with actual provider clients.
