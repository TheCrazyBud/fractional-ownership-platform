#!/bin/bash
# Stress Test Runner Script
# Gradually ramps up to 1000+ users to identify system breaking point

set -e

# Default values
BASE_URL="${BASE_URL:-http://localhost:8080}"
OUTPUT_DIR="${OUTPUT_DIR:-results}"

# Color output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Helper functions
print_success() { echo -e "${GREEN}$1${NC}"; }
print_info() { echo -e "${CYAN}$1${NC}"; }
print_warning() { echo -e "${YELLOW}$1${NC}"; }
print_error() { echo -e "${RED}$1${NC}"; }

# Help message
show_help() {
    cat << EOF
Stress Test Runner

This script runs a stress test that gradually ramps up to 1500+ concurrent users
to identify the system's breaking point and validate graceful degradation.

Usage:
    ./run-stress-test.sh [options]

Options:
    -u, --url <url>       Base URL of the API (default: http://localhost:8080)
    -o, --output <dir>    Directory for test results (default: results)
    -h, --help            Show this help message

Environment Variables:
    BASE_URL              Base URL of the API
    OUTPUT_DIR            Directory for test results

Examples:
    # Run against local server
    ./run-stress-test.sh

    # Run against staging server
    ./run-stress-test.sh -u https://staging-api.example.com

    # Custom output directory
    ./run-stress-test.sh -o stress-results

Test Stages:
    1. Ramp to 100 users (baseline)
    2. Ramp to 300 users
    3. Ramp to 500 users
    4. Ramp to 750 users
    5. Ramp to 1000 users
    6. Push to 1250 users
    7. Push to 1500 users

Expected Duration: ~60 minutes

The test will identify:
    - System breaking point (where error rate exceeds 5%)
    - Response time degradation patterns
    - Graceful vs. catastrophic failure behavior
    - Resource bottlenecks

EOF
    exit 0
}

# Parse command line arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        -u|--url)
            BASE_URL="$2"
            shift 2
            ;;
        -o|--output)
            OUTPUT_DIR="$2"
            shift 2
            ;;
        -h|--help)
            show_help
            ;;
        *)
            print_error "Unknown option: $1"
            echo "Use -h or --help for usage information"
            exit 1
            ;;
    esac
done

print_info "========================================="
print_info "STRESS TEST RUNNER"
print_info "========================================="
echo ""

# Check if k6 is installed
print_info "Checking for k6 installation..."
if ! command -v k6 &> /dev/null; then
    print_error "Error: k6 is not installed or not in PATH"
    echo ""
    print_info "To install k6:"
    print_info "  macOS (Homebrew): brew install k6"
    print_info "  Linux (Debian/Ubuntu): sudo apt-key adv --keyserver hkp://keyserver.ubuntu.com:80 --recv-keys C5AD17C747E3415A3642D57D77C6C491D6AC1D69"
    print_info "                         echo 'deb https://dl.k6.io/deb stable main' | sudo tee /etc/apt/sources.list.d/k6.list"
    print_info "                         sudo apt-get update && sudo apt-get install k6"
    print_info "  See https://k6.io/docs/getting-started/installation/ for other platforms"
    echo ""
    exit 1
fi
K6_VERSION=$(k6 version)
print_success "✓ k6 is installed: $K6_VERSION"
echo ""

# Verify server is running
print_info "Verifying server is accessible at $BASE_URL..."
if curl -s -f -o /dev/null --max-time 5 "$BASE_URL/health"; then
    print_success "✓ Server is accessible"
else
    print_warning "⚠ Warning: Could not reach server at $BASE_URL"
    print_warning "  Make sure the backend server is running before starting the test"
    echo ""
    read -p "Continue anyway? (y/N): " -n 1 -r
    echo ""
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        print_info "Test cancelled"
        exit 1
    fi
fi
echo ""

# Create output directory
if [ ! -d "$OUTPUT_DIR" ]; then
    mkdir -p "$OUTPUT_DIR"
    print_success "✓ Created output directory: $OUTPUT_DIR"
else
    print_info "Using existing output directory: $OUTPUT_DIR"
fi
echo ""

# Generate timestamp for results
TIMESTAMP=$(date +"%Y%m%d_%H%M%S")
RESULT_FILE="$OUTPUT_DIR/stress-test-$TIMESTAMP.json"
HTML_REPORT="$OUTPUT_DIR/stress-test-$TIMESTAMP.html"
SUMMARY_FILE="$OUTPUT_DIR/stress-test-$TIMESTAMP-summary.txt"

print_info "Test Configuration:"
print_info "  Base URL: $BASE_URL"
print_info "  Max Users: 1500"
print_info "  Duration: ~60 minutes"
print_info "  Results: $RESULT_FILE"
print_info "  HTML Report: $HTML_REPORT"
print_info "  Summary: $SUMMARY_FILE"
echo ""

print_warning "⚠ IMPORTANT: This is a stress test that will push your system to its limits"
print_warning "  - Expected duration: ~60 minutes"
print_warning "  - Will ramp up to 1500+ concurrent users"
print_warning "  - May cause system degradation or failure"
print_warning "  - Monitor system resources during the test"
print_warning "  - Have recovery procedures ready"
echo ""

read -p "Ready to start stress test? (y/N): " -n 1 -r
echo ""
if [[ ! $REPLY =~ ^[Yy]$ ]]; then
    print_info "Test cancelled"
    exit 0
fi
echo ""

print_success "========================================="
print_success "STARTING STRESS TEST"
print_success "========================================="
echo ""
print_info "Monitor the following during the test:"
print_info "  - Error rates at each load level"
print_info "  - Response time degradation"
print_info "  - Server CPU and memory usage"
print_info "  - Database connection pool"
print_info "  - Network throughput"
echo ""
print_info "Press Ctrl+C to stop the test early if needed"
echo ""

# Run the stress test
export BASE_URL

k6 run \
    --out json="$RESULT_FILE" \
    --summary-export="$SUMMARY_FILE" \
    scenarios/stress-test.js

EXIT_CODE=$?

echo ""
print_info "========================================="
if [ $EXIT_CODE -eq 0 ]; then
    print_success "STRESS TEST COMPLETED"
else
    print_warning "STRESS TEST COMPLETED WITH WARNINGS"
fi
print_info "========================================="
echo ""

# Generate HTML report if k6 supports it
print_info "Generating HTML report..."
if k6 run --out web="$HTML_REPORT" scenarios/stress-test.js 2>/dev/null; then
    print_success "✓ HTML report generated: $HTML_REPORT"
else
    print_info "Note: HTML report generation not available in this k6 version"
fi
echo ""

# Display results summary
if [ -f "$SUMMARY_FILE" ]; then
    print_info "Test Summary:"
    print_info "----------------------------------------"
    cat "$SUMMARY_FILE"
    print_info "----------------------------------------"
    echo ""
fi

print_info "Results saved to:"
print_info "  JSON: $RESULT_FILE"
if [ -f "$HTML_REPORT" ]; then
    print_info "  HTML: $HTML_REPORT"
fi
print_info "  Summary: $SUMMARY_FILE"
echo ""

print_info "Next Steps:"
print_info "  1. Review the HTML report for detailed metrics"
print_info "  2. Identify the breaking point (where error rate exceeded 5%)"
print_info "  3. Analyze response time degradation patterns"
print_info "  4. Check server logs for errors and bottlenecks"
print_info "  5. Review database performance metrics"
print_info "  6. Document findings in STRESS_TEST_RESULTS.md"
echo ""

print_info "To analyze results:"
print_info "  - Open HTML report in browser: $HTML_REPORT"
print_info "  - Review JSON data: $RESULT_FILE"
print_info "  - Check summary: $SUMMARY_FILE"
echo ""

if [ $EXIT_CODE -eq 0 ]; then
    print_success "Stress test completed successfully!"
else
    print_warning "Stress test completed with some failures (expected under extreme load)"
fi

exit $EXIT_CODE
