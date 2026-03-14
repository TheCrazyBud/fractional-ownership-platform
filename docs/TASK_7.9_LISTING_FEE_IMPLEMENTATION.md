# Task 7.9: Listing Fee Calculation and Charging Implementation

## Overview

This document describes the implementation of listing fee calculation and charging functionality for the Co-Ownership Marketplace Platform.

## Requirements

- **Requirement 1.6**: Platform SHALL charge listing fee to asset owner, calculated proportionally to asset valuation according to fee schedule
- **Requirement 1.7**: Platform SHALL publish listing after payment confirmation

## Implementation

### 1. Fee Model (`backend/src/models/fee.rs`)

Created a comprehensive fee model with the following components:

#### ListingFeeSchedule

A tiered fee schedule structure that calculates fees based on asset valuation:

**Default Fee Tiers:**
- $0 - $100,000: 1.0%
- $100,000 - $1,000,000: 0.75%
- $1,000,000 - $10,000,000: 0.5%
- $10,000,000+: 0.25%

**Key Methods:**
- `calculate_fee(valuation)`: Calculates the listing fee for a given asset valuation
- `get_tier(valuation)`: Returns the fee tier for a given valuation

#### ListingFeePayment

Represents listing fee payment information:
- `asset_id`: UUID of the asset
- `valuation`: Asset valuation
- `fee_amount`: Calculated fee amount
- `fee_percentage`: Fee percentage applied
- `payment_required`: Whether payment is required

### 2. Database Schema

Added new fields to the `assets` table via migration `20260127003000_add_listing_fee_fields.sql`:

```sql
ALTER TABLE assets
ADD COLUMN listing_fee_amount DECIMAL(20, 2),
ADD COLUMN listing_fee_paid BOOLEAN NOT NULL DEFAULT false,
ADD COLUMN listing_fee_paid_at TIMESTAMP,
ADD COLUMN published BOOLEAN NOT NULL DEFAULT false,
ADD COLUMN published_at TIMESTAMP;
```

**Indexes:**
- `idx_assets_published`: For querying published assets
- `idx_assets_listing_fee_paid`: For querying unpaid listing fees

### 3. Asset Model Updates

Updated `Asset` model with new fields and methods:

**New Fields:**
- `listing_fee_amount`: Calculated listing fee
- `listing_fee_paid`: Payment status
- `listing_fee_paid_at`: Payment timestamp
- `published`: Publication status
- `published_at`: Publication timestamp

**New Methods:**
- `is_listing_fee_paid()`: Check if fee has been paid
- `is_published()`: Check if asset is published
- `is_ready_for_publication()`: Check if asset is verified and fee is paid

### 4. Asset Repository Updates

Added methods to `AssetRepository` for listing fee management:

- `set_listing_fee(id, fee_amount)`: Store calculated listing fee
- `mark_listing_fee_paid(id)`: Mark fee as paid
- `publish_asset(id)`: Publish asset to marketplace
- `get_awaiting_fee_payment()`: Get assets awaiting payment
- `get_published(limit, offset)`: Get published assets

### 5. Asset Service Updates

Added listing fee functionality to `AssetService`:

**Fee Calculation:**
- `calculate_listing_fee(valuation)`: Calculate fee for a valuation
- `get_listing_fee_payment(asset_id, valuation)`: Get payment information
- `set_listing_fee(asset_id)`: Calculate and store fee for an asset

**Payment Processing:**
- `mark_listing_fee_paid(asset_id)`: Mark fee as paid
- `publish_asset(asset_id)`: Publish asset after verification
- `process_listing_fee_payment(asset_id)`: Combined payment and publication

**Query Methods:**
- `get_assets_awaiting_fee_payment()`: Get unpaid assets
- `get_published_assets(limit, offset)`: Get published assets

## Workflow

### Asset Listing with Fee Payment

1. **Asset Creation**: Asset owner creates listing
2. **Fee Calculation**: System calculates listing fee based on valuation
3. **Fee Storage**: Fee amount is stored in database
4. **Payment Collection**: Asset owner pays listing fee
5. **Fee Confirmation**: System marks fee as paid
6. **Verification**: Asset undergoes verification process
7. **Publication**: Once verified and fee paid, asset is published to marketplace

### Publication Logic

An asset can be published when:
- Verification status is `VERIFIED`
- Listing fee has been paid (`listing_fee_paid = true`)

The `is_ready_for_publication()` method checks both conditions.

## Testing

### Unit Tests

**Fee Model Tests** (`backend/src/models/fee.rs`):
- ✅ Fee calculation for all tiers
- ✅ Boundary value testing
- ✅ Zero and negative valuation handling
- ✅ Fee tier selection
- ✅ ListingFeePayment creation

**Asset Model Tests** (`backend/src/models/asset.rs`):
- ✅ Fee payment status checking
- ✅ Publication status checking
- ✅ Ready for publication validation

**Asset Service Tests** (`backend/src/services/asset.rs`):
- ✅ Fee calculation with different valuations
- ✅ Invalid valuation handling
- ✅ Fee payment information generation

### Integration Tests

Integration tests should cover:
- [ ] End-to-end asset listing with fee payment
- [ ] Fee payment and automatic publication
- [ ] Fee payment before verification (delayed publication)
- [ ] Verification before fee payment (delayed publication)

## Examples

### Calculate Listing Fee

```rust
use backend::models::fee::ListingFeeSchedule;
use rust_decimal_macros::dec;

let schedule = ListingFeeSchedule::default();

// $500,000 asset at 0.75% = $3,750
let fee = schedule.calculate_fee(dec!(500000)).unwrap();
assert_eq!(fee, dec!(3750.00));
```

### Process Listing Fee Payment

```rust
// In asset service
let asset_id = uuid::Uuid::new_v4();

// Calculate and set fee
let asset = asset_service.set_listing_fee(asset_id).await?;

// After payment is received
let asset = asset_service.process_listing_fee_payment(asset_id).await?;

// Asset is now published if verified
assert!(asset.is_published());
```

## API Endpoints (Future Work)

The following endpoints should be implemented to expose this functionality:

### GET /api/assets/:id/listing-fee
Get listing fee information for an asset.

**Response:**
```json
{
  "asset_id": "uuid",
  "valuation": 500000.00,
  "fee_amount": 3750.00,
  "fee_percentage": 0.75,
  "payment_required": true
}
```

### POST /api/assets/:id/listing-fee/payment
Record listing fee payment.

**Request:**
```json
{
  "payment_method": "crypto",
  "transaction_hash": "0x..."
}
```

**Response:**
```json
{
  "asset_id": "uuid",
  "fee_paid": true,
  "paid_at": "2024-01-27T12:00:00Z",
  "published": true,
  "published_at": "2024-01-27T12:00:00Z"
}
```

### GET /api/assets/published
Get published assets.

**Query Parameters:**
- `limit`: Number of results (default: 20)
- `offset`: Pagination offset (default: 0)

**Response:**
```json
{
  "assets": [...],
  "total": 100,
  "limit": 20,
  "offset": 0
}
```

## Property-Based Testing (Task 7.10)

The next task (7.10) will implement property-based tests for:

**Property 5: Listing Fee Calculation**
- For any asset with valuation V, the calculated listing fee SHALL be proportional to V according to the fee schedule
- Payment SHALL be required before publication
- Validates Requirements 1.6, 1.7

## Compliance

This implementation satisfies:
- ✅ **Requirement 1.6**: Fee calculation based on valuation with tiered schedule
- ✅ **Requirement 1.7**: Publication only after payment confirmation
- ✅ Database schema supports fee tracking
- ✅ Service layer provides complete fee management
- ✅ Asset model includes publication readiness checks

## Future Enhancements

1. **Configurable Fee Schedule**: Allow platform administrators to modify fee tiers
2. **Fee Discounts**: Support promotional discounts or volume-based pricing
3. **Payment Integration**: Integrate with payment service for automated collection
4. **Fee Refunds**: Handle refunds for rejected listings
5. **Fee History**: Track fee changes over time
6. **Multi-Currency Support**: Support fee payment in different cryptocurrencies

## Related Files

- `backend/src/models/fee.rs` - Fee model and calculation logic
- `backend/src/models/asset.rs` - Asset model with fee fields
- `backend/src/repositories/asset.rs` - Asset repository with fee methods
- `backend/src/services/asset.rs` - Asset service with fee functionality
- `migrations/20260127003000_add_listing_fee_fields.sql` - Database migration

## Conclusion

The listing fee calculation and charging functionality has been successfully implemented with:
- Tiered fee schedule based on asset valuation
- Database schema for tracking fee payment status
- Service methods for fee calculation, payment, and publication
- Comprehensive unit tests
- Clear separation of concerns between models, repositories, and services

The implementation is ready for integration with payment processing and API endpoints.
