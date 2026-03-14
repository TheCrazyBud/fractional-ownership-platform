#!/bin/bash
# Quick start script for running normal load test

set -e

echo "=========================================="
echo "Normal Load Test - Quick Start"
echo "=========================================="
echo ""

# Check if k6 is installed
if ! command -v k6 &> /dev/null; then
    echo "❌ k6 is not installed"
    echo ""
    echo "Please install k6:"
    echo "  macOS:   brew install k6"
    echo "  Linux:   See NORMAL_LOAD_TEST_GUIDE.md"
    echo "  Windows: choco install k6"
    exit 1
fi

echo "✅ k6 is installed ($(k6 version))"
echo ""

# Check if backend is running
BASE_URL=${BASE_URL:-http://localhost:8080}
echo "Checking backend service at $BASE_URL..."

if curl -s -f "$BASE_URL/health" > /dev/null 2>&1; then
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
echo "Concurrent Users: 100"
echo "Test Duration:    30 minutes"
echo "Ramp-up:          5 minutes"
echo "Ramp-down:        5 minutes"
echo "Total Time:       40 minutes"
echo ""
echo "User Behavior Mix:"
echo "  - 70% Browse assets"
echo "  - 20% Make investments"
echo "  - 10% Check portfolio"
echo ""
echo "Performance Targets:"
echo "  - Response time (p95): < 2 seconds"
echo "  - Response time (p99): < 5 seconds"
echo "  - Error rate:          < 1%"
echo "  - Check pass rate:     > 95%"
echo ""
echo "=========================================="
echo ""

# Create results directory if it doesn't exist
mkdir -p results

# Ask for confirmation
read -p "Start the normal load test? (y/N) " -n 1 -r
echo
if [[ ! $REPLY =~ ^[Yy]$ ]]; then
    echo "Test cancelled"
    exit 0
fi

echo ""
echo "Starting normal load test..."
echo "This will take approximately 40 minutes"
echo ""

# Run the test
TIMESTAMP=$(date +%Y%m%d_%H%M%S)
RESULTS_FILE="results/normal-load-${TIMESTAMP}.json"

if k6 run --out json="$RESULTS_FILE" scenarios/normal-load.js; then
    echo ""
    echo "=========================================="
    echo "✅ Test completed successfully!"
    echo "=========================================="
    echo ""
    echo "Results saved to: $RESULTS_FILE"
    echo ""
    echo "Next steps:"
    echo "  1. Review the test results above"
    echo "  2. Check the detailed metrics in $RESULTS_FILE"
    echo "  3. Analyze backend logs for any errors"
    echo "  4. Review system resource usage"
    echo "  5. If successful, proceed to peak load test (task 9.3)"
    echo ""
else
    echo ""
    echo "=========================================="
    echo "❌ Test failed or was interrupted"
    echo "=========================================="
    echo ""
    echo "Troubleshooting:"
    echo "  1. Check backend logs for errors"
    echo "  2. Verify database is running"
    echo "  3. Check system resources (CPU, memory, disk)"
    echo "  4. Review NORMAL_LOAD_TEST_GUIDE.md for more help"
    echo ""
    exit 1
fi
