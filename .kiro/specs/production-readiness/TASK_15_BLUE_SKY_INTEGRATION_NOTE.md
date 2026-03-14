# Task 15.3: State Eligibility Integration Note

## Integration Point

State eligibility checking should be integrated into the payment flow at `backend/src/handlers/payment.rs` in the `initiate_payment` handler.

## Recommended Integration

Add the following check after the investment limits check (around line 145):

```rust
// STEP 1.5: Check state eligibility (Requirement 12.7)
// Note: This requires BlueSkyComplianceService to be added to handler dependencies
let state_eligible = blue_sky_service
    .check_investor_eligibility(user_id, asset_id)
    .await?;

if !state_eligible {
    return Err(AppError::ValidationError(
        "Investment not available in your state. State registration required.".to_string()
    ));
}
```

## Handler Updates Needed

1. Add `BlueSkyComplianceService` to the handler's `Data<>` dependencies
2. Add the state eligibility check before creating the payment
3. Update error messages to inform users about state restrictions
4. Update frontend to display state-specific availability

## Frontend Updates

The frontend should:
1. Display state restrictions on asset detail pages
2. Show which states an offering is available in
3. Provide clear error messages when users from restricted states attempt to invest
4. Allow filtering assets by state availability

## Status

This integration is documented but not yet implemented in the payment handler to avoid breaking existing functionality. The BlueSkyComplianceService is fully implemented and ready to be integrated when the handler dependencies are updated.

## Next Steps

1. Update payment handler to include BlueSkyComplianceService dependency
2. Add state eligibility check in payment flow
3. Update frontend to show state restrictions
4. Test with various state scenarios
