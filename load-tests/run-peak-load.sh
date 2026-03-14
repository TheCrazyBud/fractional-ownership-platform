#!/bin/bash
# Quick start script for running peak load test (Bash)

set -e

echo "=========================================="
echo "Peak Load Test - Quick Start"
echo "=========================================="
echo ""

# Check if k6 is installed
if command -v k6 &> /dev/null; then
    K6_VERSION=$(k6 version 2>&1)
    echo "✅ k6 is installed ($K6_VERSION)"
else
    echo "❌ k6 is not installed"
    echo ""
    echo "Please install k6:"
    echo "  macOS: brew install k6"
    echo "  Linux: sudo apt-get install k6"
    echo "  Or download from: https://k6.io/docs/getting-started/installation/"
    exit 1
fi

echo ""

# Check if backend is running
BASE_URL=${BASE_URL:-http://localhost:8080}
echo "Checking backend service at $BASE_URL..."

if curl -s -f -o /dev/null "$BASE_URL/health"; then
    echo "✅ Backend service is running"
else
    echo "⚠️  Backend service is not responding at $BASE_URL"
    echo "   Make sure the backend is running before starting the test"
    echo ""
    read -p "Continue anyway? (y/N) " -n 1 -r
    echo
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        exit 1
    fi
fi

echo ""
echo "=========================================="
echo "Test Configuration"
echo "=========================================="
echo "Concurrent Users: 500 (5x normal load)"
echo "Test Duration:    15 minutes"
echo "Ramp-up:          2 minutes"
echo "Ramp-down:        2 minutes"
echo "Total Time:       19 minutes"
echo ""
echo "User Behavior Mix:"
echo "  - 70% Browse assets"
echo "  - 20% Make investments"
echo "  - 10% Check portfolio"
echo ""
echo "Performance Targets (Relaxed for Peak):"
echo "  - Response time (p95): < 3 seconds"
echo "  - Response time (p99): < 8 seconds"
echo "  - Error rate:          < 2%"
echo "  - Check pass rate:     > 90%"
echo ""
echo "⚠️  WARNING: This test simulates peak traffic!"
echo "   Ensure your system has adequate resources:"
echo "   - CPU: 4+ cores recommended"
echo "   - RAM: 8GB+ recommended"
echo "   - Database: Properly tuned connection pool"
echo ""
echo "=========================================="
echo ""

# Create results directory if it doesn't exist
mkdir -p results

# Ask for confirmation
read -p "Start the peak load test? (y/N) " -n 1 -r
echo
if [[ ! $REPLY =~ ^[Yy]$ ]]; then
    echo "Test cancelled"
    exit 0
fi

echo ""
echo "Starting peak load test..."
echo "This will take approximately 19 minutes"
echo ""

# Run the test
TIMESTAMP=$(date +%Y%m%d_%H%M%S)
RESULTS_FILE="results/peak-load-$TIMESTAMP.json"

if k6 run --out "json=$RESULTS_FILE" scenarios/peak-load.js; then
    echo ""
    echo "=========================================="
    echo "✅ Test completed successfully!"
    echo "=========================================="
    echo ""
    echo "Results saved to: $RESULTS_FILE"
    echo ""
    echo "Next steps:"
    echo "  1. Review the test results above"
    echo "  2. Compare with normal load test results"
    echo "  3. Check the detailed metrics in $RESULTS_FILE"
    echo "  4. Analyze backend logs for any errors"
    echo "  5. Review system resource usage during peak"
    echo "  6. Identify any bottlenecks or performance issues"
    echo "  7. If successful, proceed to stress test (task 9.4)"
    echo ""
    echo "Key Metrics to Review:"
    echo "  - Did response times stay under thresholds?"
    echo "  - Was error rate below 2%?"
    echo "  - Did the system auto-scale appropriately?"
    echo "  - Were there any database connection issues?"
    echo "  - Did memory usage remain stable?"
    echo ""
else
    echo ""
    echo "=========================================="
    echo "❌ Test failed or was interrupted"
    echo "=========================================="
    echo ""
    echo "Troubleshooting:"
    echo "  1. Check backend logs for errors"
    echo "  2. Verify database is running and not overloaded"
    echo "  3. Check system resources (CPU, memory, disk)"
    echo "  4. Review database connection pool settings"
    echo "  5. Check for memory leaks or resource exhaustion"
    echo "  6. Review PEAK_LOAD_TEST_GUIDE.md for more help"
    echo ""
    echo "Common Issues:"
    echo "  - Database connection pool exhausted"
    echo "  - Insufficient system resources"
    echo "  - Memory leaks under sustained load"
    echo "  - Slow database queries"
    echo "  - Network bandwidth limitations"
    echo ""
    exit 1
fi
