#!/bin/bash

# Endurance Test Runner Script
# Runs 24-hour endurance test with 50 concurrent users
# Monitors for memory leaks, connection leaks, and long-term stability

set -e

echo "========================================="
echo "24-HOUR ENDURANCE TEST"
echo "========================================="
echo ""
echo "This test will run for 24 hours with 50 concurrent users"
echo "to detect memory leaks, connection leaks, and stability issues."
echo ""
echo "Test Configuration:"
echo "  - Duration: 24 hours"
echo "  - Concurrent Users: 50"
echo "  - Ramp-up: 5 minutes"
echo "  - Ramp-down: 5 minutes"
echo ""
echo "Monitoring:"
echo "  - Memory leak indicators"
echo "  - Database connection pool utilization"
echo "  - Long-running requests (>10s)"
echo "  - Timeout errors"
echo "  - Response time degradation"
echo ""
echo "WARNING: This test will run for 24 hours!"
echo "Make sure you have:"
echo "  1. Sufficient system resources"
echo "  2. Monitoring in place (Datadog, Grafana, etc.)"
echo "  3. Alerting configured for critical issues"
echo "  4. Someone on-call to respond to issues"
echo ""
read -p "Are you sure you want to start the 24-hour test? (yes/no): " confirm

if [ "$confirm" != "yes" ]; then
    echo "Test cancelled."
    exit 0
fi

echo ""
echo "Starting endurance test..."
echo "Test will complete in approximately 24 hours"
echo ""

# Check if k6 is installed
if ! command -v k6 &> /dev/null; then
    echo "Error: k6 is not installed"
    echo "Install k6: https://k6.io/docs/getting-started/installation/"
    exit 1
fi

# Set environment variables
export BASE_URL=${BASE_URL:-http://localhost:8080}
export FRONTEND_URL=${FRONTEND_URL:-http://localhost:3000}

echo "Configuration:"
echo "  Base URL: $BASE_URL"
echo "  Frontend URL: $FRONTEND_URL"
echo ""

# Create results directory
RESULTS_DIR="results/endurance-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$RESULTS_DIR"

echo "Results will be saved to: $RESULTS_DIR"
echo ""

# Run the endurance test with JSON output for analysis
echo "Starting k6 endurance test..."
echo "Progress will be logged every hour"
echo ""

k6 run \
  --out json="$RESULTS_DIR/results.json" \
  --summary-export="$RESULTS_DIR/summary.json" \
  scenarios/endurance-test.js \
  2>&1 | tee "$RESULTS_DIR/test.log"

echo ""
echo "========================================="
echo "ENDURANCE TEST COMPLETED"
echo "========================================="
echo ""
echo "Results saved to: $RESULTS_DIR"
echo ""
echo "Next Steps:"
echo "  1. Review summary: cat $RESULTS_DIR/summary.json"
echo "  2. Review full log: cat $RESULTS_DIR/test.log"
echo "  3. Generate HTML report:"
echo "     k6 report $RESULTS_DIR/results.json --output $RESULTS_DIR/report.html"
echo "  4. Check server metrics (memory, CPU, connections)"
echo "  5. Review application logs for errors"
echo "  6. Document findings in ENDURANCE_TEST_RESULTS.md"
echo ""
echo "Key Metrics to Check:"
echo "  - http_req_duration trend (should be stable)"
echo "  - memory_leak_indicator (should stay near 1.0)"
echo "  - connection_pool_utilization (should not approach 100%)"
echo "  - long_running_requests count (should be minimal)"
echo "  - timeout_errors count (should be zero)"
echo ""
