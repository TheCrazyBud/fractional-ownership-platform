# Backend Test Fix Plan

**Date**: January 31, 2026  
**Status**: In Progress  
**Priority**: HIGH

## Overview

The backend has 286 compilation errors in test code that need to be fixed before the system can be considered production-ready. This document outlines a systematic approach to fixing these errors.

---

## Error Analysis

### Error Categories

Based on the compilation output, errors fall into these categories:

1. **Missing Struct Fields** (E0063) - ~40%
   - Test setup code uses old struct definitions
   - New fields added to models not reflected in tests

2. **Type Mismatches** (E0308) - ~25%
   - Function signatures changed
   - Return types don't match expectations

3. **Unresolved Imports** (E0433) - ~15%
   - Modules reorganized
   - Types moved to different locations

4. **Missing Trait Implementations** (E0277) - ~10%
   - New trait bounds added
   - Mock objects don't implement required traits

5. **Function Argument Mismatches** (E0061) - ~10%
   - Function parameters changed
   - Missing or extra arguments

---

## Fix Strategy

### Phase 1: Service Tests (Priority: HIGH)
**Estimated Time**: 2-3 days

These tests are in `backend/src/services/*_test.rs` and test core business logic.

#### Files to Fix:
1. ✅ `auth_test.rs` - Authentication service tests
2. ✅ `compliance_test.rs` - KYC/AML compliance tests
3. ✅ `jurisdiction_test.rs` - Jurisdiction determination tests
4. ✅ `oracle_test.rs` - Price oracle tests
5. ✅ `payment_test.rs` - Payment processing tests
6. ✅ `payment_double_spend_test.rs` - Double-spend prevention
7. ✅ `payment_finality_test.rs` - Payment finality tests
8. ✅ `payment_token_transfer_test.rs` - Token transfer tests
9. ✅ `sanctions_test.rs` - Sanctions screening tests

#### Approach:
1. Read current service implementation
2. Identify changed function signatures
3. Update test setup code
4. Fix struct initialization
5. Update assertions
6. Run tests and iterate

### Phase 2: Integration Tests (Priority: HIGH)
**Estimated Time**: 2-3 days

These tests are in `backend/tests/*.rs` and test end-to-end workflows.

#### Files to Fix:
1. ✅ `asset_service_test.rs` - Asset listing and management
2. ✅ `booking_service_test.rs` - Usage booking
3. ✅ `governance_service_test.rs` - Proposal and voting
4. ✅ `market_service_test.rs` - Market orders
5. ✅ `market_buy_order_test.rs` - Buy order fulfillment
6. ✅ `notification_service_test.rs` - Notifications
7. ✅ `revenue_service_test.rs` - Revenue distribution
8. ✅ `spv_service_test.rs` - SPV creation
9. ✅ `user_registration_test.rs` - User registration
10. ✅ `verification_service_test.rs` - Document verification

#### Approach:
1. Set up test database
2. Create test fixtures
3. Fix service initialization
4. Update API calls
5. Verify end-to-end flows

### Phase 3: Job Tests (Priority: MEDIUM)
**Estimated Time**: 1 day

Background job tests for scheduled tasks.

#### Files to Fix:
1. ✅ `distribution_calculation_test.rs`
2. ✅ `distribution_transfer_test.rs`
3. ✅ `vote_tallying_test.rs`

### Phase 4: Feature Tests (Priority: MEDIUM)
**Estimated Time**: 1-2 days

Specific feature integration tests.

#### Files to Fix:
1. ✅ `csv_export_test.rs`
2. ✅ `dao_membership_unit_test.rs`
3. ✅ `dao_membership_update_test.rs`
4. ✅ `income_tracking_test.rs`
5. ✅ `performance_metrics_test.rs`
6. ✅ `portfolio_valuation_test.rs`
7. ✅ `proposal_execution_test.rs`
8. ✅ `usage_day_allocation_test.rs`

### Phase 5: Integration Test Suite (Priority: LOW)
**Estimated Time**: 1 day

Main integration test file.

#### Files to Fix:
1. ✅ `integration_test.rs` - Main integration test suite
2. ✅ `sanctions_integration_test.rs` - Sanctions integration

---

## Common Fixes Needed

### 1. Service Initialization

**Old Pattern**:
```rust
let service = PaymentService::new(pool.clone());
```

**New Pattern** (likely):
```rust
let service = PaymentService::new(
    pool.clone(),
    config.clone(),
    oracle_service.clone(),
);
```

### 2. Struct Field Updates

**Old Pattern**:
```rust
let payment = Payment {
    id: Uuid::new_v4(),
    amount: dec!(100.0),
    status: PaymentStatus::Pending,
};
```

**New Pattern** (add missing fields):
```rust
let payment = Payment {
    id: Uuid::new_v4(),
    amount: dec!(100.0),
    status: PaymentStatus::Pending,
    payment_chain: PaymentChain::Solana,
    created_at: Utc::now(),
    updated_at: Utc::now(),
};
```

### 3. Function Signature Updates

**Old Pattern**:
```rust
service.create_payment(amount).await?;
```

**New Pattern**:
```rust
service.create_payment(amount, chain, address).await?;
```

### 4. Import Updates

**Old Pattern**:
```rust
use crate::models::Payment;
```

**New Pattern**:
```rust
use crate::models::payment::{Payment, PaymentStatus, PaymentChain};
```

---

## Test Helpers Needed

### 1. Database Setup Helper

```rust
async fn setup_test_db() -> PgPool {
    // Create test database
    // Run migrations
    // Return pool
}

async fn cleanup_test_db(pool: &PgPool) {
    // Clean up test data
}
```

### 2. Mock Service Factory

```rust
fn create_mock_oracle_service() -> Arc<OracleService> {
    // Create mock oracle with test data
}

fn create_mock_payment_service(pool: PgPool) -> Arc<PaymentService> {
    // Create payment service with test config
}
```

### 3. Test Data Fixtures

```rust
fn create_test_user() -> User {
    User {
        id: Uuid::new_v4(),
        email: "test@example.com".to_string(),
        wallet_address: "test_wallet".to_string(),
        created_at: Utc::now(),
        kyc_status: KycStatus::Approved,
    }
}

fn create_test_asset() -> Asset {
    // Return test asset
}
```

---

## Progress Tracking

### Phase 1: Service Tests
- [ ] auth_test.rs
- [ ] compliance_test.rs
- [ ] jurisdiction_test.rs
- [ ] oracle_test.rs
- [ ] payment_test.rs
- [ ] payment_double_spend_test.rs
- [ ] payment_finality_test.rs
- [ ] payment_token_transfer_test.rs
- [ ] sanctions_test.rs

### Phase 2: Integration Tests
- [ ] asset_service_test.rs
- [ ] booking_service_test.rs
- [ ] governance_service_test.rs
- [ ] market_service_test.rs
- [ ] market_buy_order_test.rs
- [ ] notification_service_test.rs
- [ ] revenue_service_test.rs
- [ ] spv_service_test.rs
- [ ] user_registration_test.rs
- [ ] verification_service_test.rs

### Phase 3: Job Tests
- [ ] distribution_calculation_test.rs
- [ ] distribution_transfer_test.rs
- [ ] vote_tallying_test.rs

### Phase 4: Feature Tests
- [ ] csv_export_test.rs
- [ ] dao_membership_unit_test.rs
- [ ] dao_membership_update_test.rs
- [ ] income_tracking_test.rs
- [ ] performance_metrics_test.rs
- [ ] portfolio_valuation_test.rs
- [ ] proposal_execution_test.rs
- [ ] usage_day_allocation_test.rs

### Phase 5: Integration Suite
- [ ] integration_test.rs
- [ ] sanctions_integration_test.rs

---

## Testing Workflow

### 1. Fix Individual Test File
```bash
# Compile specific test
cargo test --test asset_service_test --no-run

# Run specific test
cargo test --test asset_service_test

# Run with output
cargo test --test asset_service_test -- --nocapture
```

### 2. Fix All Tests in Category
```bash
# Compile all tests
cargo test --no-run

# Run all tests
cargo test

# Run with parallel execution
cargo test -- --test-threads=4
```

### 3. Continuous Testing
```bash
# Watch mode (requires cargo-watch)
cargo watch -x test

# Run on file change
cargo watch -x 'test --test asset_service_test'
```

---

## Success Criteria

### Phase Completion
- ✅ All tests in phase compile without errors
- ✅ All tests pass
- ✅ No warnings related to test code
- ✅ Test coverage documented

### Overall Completion
- ✅ All 286 compilation errors fixed
- ✅ All tests passing
- ✅ Test coverage > 70%
- ✅ CI/CD pipeline green
- ✅ Documentation updated

---

## Risk Mitigation

### Risks
1. **Test data dependencies** - Tests may depend on specific database state
2. **External service mocks** - Need proper mocking for external APIs
3. **Async test complexity** - Tokio runtime setup issues
4. **Database migrations** - Test database may be out of sync

### Mitigation Strategies
1. Use database transactions for test isolation
2. Create comprehensive mock factories
3. Use `#[tokio::test]` consistently
4. Run migrations before each test suite
5. Document test dependencies clearly

---

## Next Steps

1. **Immediate**: Start with Phase 1 - Service Tests
2. **Create test helpers** in `backend/tests/common/mod.rs`
3. **Set up test database** configuration
4. **Fix one test file completely** as a template
5. **Document patterns** for team consistency

---

## Estimated Timeline

| Phase | Duration | Start Date | End Date |
|-------|----------|------------|----------|
| Phase 1 | 2-3 days | Jan 31 | Feb 2-3 |
| Phase 2 | 2-3 days | Feb 3-4 | Feb 5-7 |
| Phase 3 | 1 day | Feb 7-8 | Feb 8-9 |
| Phase 4 | 1-2 days | Feb 9 | Feb 10-11 |
| Phase 5 | 1 day | Feb 11 | Feb 12 |
| **Total** | **7-10 days** | **Jan 31** | **Feb 9-12** |

---

## Resources Needed

1. **Test Database**: PostgreSQL instance for testing
2. **Mock Data**: Fixtures for common test scenarios
3. **Documentation**: Updated API documentation
4. **CI/CD**: Automated test runner
5. **Code Review**: Peer review for test fixes

---

## Notes

- Keep test fixes minimal - only fix what's broken
- Don't refactor working code while fixing tests
- Document any API changes discovered
- Update service documentation as needed
- Create issues for any bugs found during testing

