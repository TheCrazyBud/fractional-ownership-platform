# Task 9.8: Oracle Failure Handling Implementation

## Overview

This document describes the implementation of oracle failure handling for the Co-Ownership Marketplace platform. The implementation adds resilience and safety mechanisms to handle oracle failures gracefully, preventing payment processing with stale or unavailable price data.

## Requirements

**Requirement 10.8**: IF all oracles fail, THEN THE Platform SHALL pause payment processing and alert administrators.

## Implementation Details

### 1. Circuit Breaker Pattern

The circuit breaker pattern is implemented to prevent cascading failures when oracles become unavailable.

#### Circuit Breaker States

```rust
pub enum CircuitBreakerState {
    Closed,    // Normal operation - requests allowed
    Open,      // All requests fail immediately
    HalfOpen,  // Testing if service recovered
}
```

#### Circuit Breaker Configuration

- **Failure Threshold**: 5 consecutive failures trigger circuit opening
- **Recovery Timeout**: 5 minutes before attempting recovery (half-open state)
- **Automatic Recovery**: Circuit closes on first successful request in half-open state

#### Circuit Breaker Behavior

1. **Closed State**: All oracle requests proceed normally
2. **Open State**: All oracle requests fail immediately without making external calls
3. **Half-Open State**: After recovery timeout, allows one test request
   - Success → Circuit closes, normal operation resumes
   - Failure → Circuit remains open, timer resets

### 2. Payment Processing Pause

When all oracles fail or the circuit breaker opens, payment processing is automatically paused to prevent processing payments with stale or unavailable price data.

#### Pause Mechanism

```rust
// Check if payment processing is paused
pub fn is_payment_processing_paused(&self) -> bool

// Pause payment processing (called on oracle failure)
pub fn pause_payment_processing(&self)

// Resume payment processing (called on oracle recovery)
pub fn resume_payment_processing(&self)
```

#### Behavior

- **Automatic Pause**: Triggered when circuit breaker opens
- **Automatic Resume**: Triggered when circuit breaker closes after recovery
- **Manual Control**: Administrators can manually reset circuit breaker
- **Error Handling**: All price queries return error when paused

### 3. Administrator Alerts

The system sends alerts to administrators when oracle failures occur, providing visibility into system health.

#### Alert Severity Levels

```rust
pub enum AlertSeverity {
    Info,      // Informational alerts
    Warning,   // Warning alerts
    Critical,  // Critical alerts requiring immediate attention
}
```

#### Alert Types

1. **Critical Alerts**:
   - Circuit breaker opened
   - All oracle sources failed
   - Payment processing paused

2. **Warning Alerts**:
   - Insufficient oracle responses (< 3 sources)
   - Individual oracle source failures

3. **Info Alerts**:
   - Circuit breaker reset by administrator
   - Payment processing resumed
   - Oracle recovery detected

#### Alert Structure

```rust
pub struct OracleAlert {
    pub id: Uuid,
    pub severity: AlertSeverity,
    pub message: String,
    pub created_at: DateTime<Utc>,
    pub context: HashMap<String, String>,
}
```

#### Alert Delivery

- **Logging**: All alerts are logged with appropriate severity levels
- **History**: Last 100 alerts stored in memory for review
- **Future Integration**: Ready for integration with:
  - Email notifications (SendGrid, AWS SES)
  - SMS notifications (Twilio)
  - Monitoring systems (PagerDuty, Datadog, Sentry)
  - Slack/Discord webhooks

### 4. Integration with Existing Oracle Service

The failure handling is integrated into all oracle price fetching methods:

#### `get_current_prices()`

```rust
pub async fn get_current_prices(&self) -> Result<CryptoPrices, AppError>
```

- Checks if payment processing is paused
- Checks circuit breaker before making requests
- Records success/failure for circuit breaker tracking
- Sends alerts on critical failures
- Returns error if all oracles fail

#### `get_aggregated_btc_price()`, `get_aggregated_eth_price()`, `get_aggregated_sol_price()`

```rust
pub async fn get_aggregated_btc_price(&self) -> Result<AggregatedPrice, AppError>
pub async fn get_aggregated_eth_price(&self) -> Result<AggregatedPrice, AppError>
pub async fn get_aggregated_sol_price(&self) -> Result<AggregatedPrice, AppError>
```

- Check payment processing pause status
- Check circuit breaker before aggregation
- Send warning alerts if insufficient oracle responses (< 3)
- Record success/failure for circuit breaker tracking

### 5. Administrative Controls

Administrators have manual control over the failure handling system:

#### Manual Circuit Breaker Reset

```rust
pub fn reset_circuit_breaker(&self)
```

- Resets circuit breaker to closed state
- Resumes payment processing
- Sends info alert about manual reset
- Useful after investigating and resolving oracle issues

#### Alert History Review

```rust
pub fn get_alert_history(&self) -> Vec<OracleAlert>
```

- Returns last 100 alerts
- Provides visibility into recent oracle health
- Useful for debugging and monitoring

#### Circuit Breaker State Query

```rust
pub fn get_circuit_breaker_state(&self) -> CircuitBreakerState
```

- Returns current circuit breaker state
- Useful for monitoring dashboards

## Testing

### Unit Tests

Comprehensive unit tests cover all failure handling scenarios:

1. **Circuit Breaker Tests**:
   - `test_circuit_breaker_new()` - Initial state
   - `test_circuit_breaker_record_success()` - Success tracking
   - `test_circuit_breaker_record_failure()` - Failure tracking and opening
   - `test_circuit_breaker_can_attempt_closed()` - Closed state behavior
   - `test_circuit_breaker_can_attempt_open()` - Open state behavior
   - `test_circuit_breaker_can_attempt_half_open()` - Recovery behavior
   - `test_circuit_breaker_reset()` - Manual reset

2. **Alert Tests**:
   - `test_oracle_alert_new()` - Alert creation
   - `test_oracle_alert_with_context()` - Context attachment
   - `test_alert_history()` - Alert storage
   - `test_alert_history_limit()` - History size limit

3. **Payment Processing Tests**:
   - `test_payment_processing_pause_and_resume()` - Pause/resume mechanism
   - `test_get_current_prices_when_paused()` - Error handling when paused

4. **Integration Tests**:
   - `test_circuit_breaker_state_tracking()` - State transitions
   - `test_circuit_breaker_reset_by_admin()` - Admin controls
   - `test_circuit_breaker_recovery()` - Automatic recovery
   - `test_check_circuit_breaker_when_open()` - Request blocking

### Running Tests

```bash
# Run all oracle tests
cargo test --package backend --lib services::oracle::tests

# Run specific failure handling tests
cargo test --package backend --lib services::oracle::tests::test_circuit_breaker
cargo test --package backend --lib services::oracle::tests::test_alert
cargo test --package backend --lib services::oracle::tests::test_payment_processing
```

## Usage Examples

### Basic Usage

```rust
use backend::services::oracle::OracleService;

// Create oracle service
let oracle = OracleService::new("https://api.mainnet-beta.solana.com")?;

// Get current prices (with automatic failure handling)
match oracle.get_current_prices().await {
    Ok(prices) => {
        println!("BTC: ${}, ETH: ${}, SOL: ${}", 
            prices.btc_usd, prices.eth_usd, prices.sol_usd);
    }
    Err(e) => {
        // Handle error - payment processing may be paused
        eprintln!("Oracle error: {}", e);
        
        // Check if payment processing is paused
        if oracle.is_payment_processing_paused() {
            eprintln!("Payment processing is paused due to oracle failures");
        }
    }
}
```

### Administrative Monitoring

```rust
// Check circuit breaker state
let state = oracle.get_circuit_breaker_state();
println!("Circuit breaker state: {:?}", state);

// Review alert history
let alerts = oracle.get_alert_history();
for alert in alerts {
    println!("[{:?}] {}: {}", 
        alert.severity, 
        alert.created_at, 
        alert.message
    );
}

// Manually reset circuit breaker after investigation
if state == CircuitBreakerState::Open {
    println!("Resetting circuit breaker...");
    oracle.reset_circuit_breaker();
}
```

### Payment Service Integration

```rust
// In payment service, check oracle status before processing
if oracle.is_payment_processing_paused() {
    return Err(AppError::ServiceUnavailable(
        "Payment processing is temporarily paused due to oracle issues".to_string()
    ));
}

// Proceed with payment processing
let prices = oracle.get_current_prices().await?;
// ... process payment with current prices
```

## Error Handling

### Error Types

1. **Circuit Breaker Open**:
   ```
   "Oracle circuit breaker is open - payment processing paused"
   ```
   - Returned when circuit breaker is in open state
   - Indicates repeated oracle failures
   - Requires administrator intervention or automatic recovery

2. **Payment Processing Paused**:
   ```
   "Payment processing is paused due to oracle failures"
   ```
   - Returned when payment processing is explicitly paused
   - Prevents processing with stale price data

3. **All Oracles Failed**:
   ```
   "All oracle sources failed - payment processing paused"
   ```
   - Returned when all oracle sources fail simultaneously
   - Triggers circuit breaker opening and payment pause

4. **Insufficient Oracle Responses**:
   ```
   "Insufficient oracle responses: got X, need 3+"
   ```
   - Returned when fewer than 3 oracles respond
   - Triggers warning alert but may not open circuit breaker

## Monitoring and Observability

### Metrics to Monitor

1. **Circuit Breaker State**:
   - Current state (Closed/Open/HalfOpen)
   - Time in current state
   - Number of state transitions

2. **Failure Counts**:
   - Consecutive failures
   - Total failures per time period
   - Failure rate by oracle source

3. **Alert Counts**:
   - Critical alerts per hour
   - Warning alerts per hour
   - Alert resolution time

4. **Payment Processing**:
   - Pause duration
   - Number of rejected requests during pause
   - Recovery time

### Logging

All failure handling events are logged with appropriate severity:

```
[ERROR] Circuit breaker OPENED after 5 consecutive failures
[ERROR] Payment processing PAUSED due to oracle failures
[ERROR] ORACLE ALERT [CRITICAL]: All oracle sources failed - no price data available
[WARN] ORACLE ALERT [WARNING]: Insufficient BTC/USD oracle responses: got 2, need 3+
[INFO] Oracle recovered - circuit breaker closed
[INFO] Payment processing RESUMED - oracles recovered
[INFO] ORACLE ALERT [INFO]: Circuit breaker manually reset by administrator
```

## Future Enhancements

1. **Advanced Alert Delivery**:
   - Email notifications via SendGrid/AWS SES
   - SMS notifications via Twilio
   - PagerDuty integration for on-call alerts
   - Slack/Discord webhooks for team notifications

2. **Metrics Dashboard**:
   - Real-time circuit breaker state visualization
   - Oracle health metrics
   - Alert history timeline
   - Failure rate graphs

3. **Configurable Thresholds**:
   - Adjustable failure threshold
   - Configurable recovery timeout
   - Per-oracle source thresholds

4. **Automatic Remediation**:
   - Automatic oracle source rotation
   - Fallback to backup oracle providers
   - Gradual recovery with rate limiting

5. **Historical Analysis**:
   - Failure pattern detection
   - Predictive alerting
   - Root cause analysis tools

## Security Considerations

1. **Access Control**: Circuit breaker reset should be restricted to administrators
2. **Alert Sensitivity**: Avoid exposing sensitive system details in alerts
3. **Rate Limiting**: Prevent alert spam from overwhelming notification systems
4. **Audit Trail**: All manual interventions should be logged for compliance

## Performance Impact

- **Minimal Overhead**: Circuit breaker checks are in-memory operations
- **No Additional Latency**: Checks occur before external API calls
- **Memory Usage**: Alert history limited to 100 entries (~10KB)
- **Thread Safety**: All state managed with RwLock for concurrent access

## Compliance

This implementation satisfies:

- **Requirement 10.8**: Pause payment processing and alert administrators on oracle failure
- **Property 51**: Oracle failure handling validation

## Related Documentation

- [Task 9.1: Pyth Network Integration](./TASK_9.1_PYTH_INTEGRATION.md)
- [Task 9.2: Chainlink Integration](./TASK_9.2_CHAINLINK_INTEGRATION.md)
- [Task 9.3: Bitcoin Price Feeds](./TASK_9.3_BITCOIN_PRICE_FEEDS.md)
- [Task 9.4: Multi-Oracle Aggregation](./TASK_9.4_MULTI_ORACLE_AGGREGATION.md)
- [Task 9.7: Price History Storage](./TASK_9.7_PRICE_HISTORY_STORAGE.md)

## Conclusion

The oracle failure handling implementation provides robust protection against oracle failures through:

1. **Circuit Breaker Pattern**: Prevents cascading failures and allows automatic recovery
2. **Payment Processing Pause**: Ensures payments are never processed with stale data
3. **Administrator Alerts**: Provides visibility and enables rapid response
4. **Comprehensive Testing**: Validates all failure scenarios
5. **Administrative Controls**: Enables manual intervention when needed

This implementation ensures the platform can handle oracle failures gracefully while maintaining system integrity and user safety.
