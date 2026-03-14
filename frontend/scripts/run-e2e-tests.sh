#!/bin/bash

# E2E Test Runner Script
# Provides convenient commands for running E2E tests locally

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Default values
BROWSER="chromium"
HEADED=false
DEBUG=false
UI=false
REPORT=false
SUITE=""

# Help message
show_help() {
    echo "E2E Test Runner"
    echo ""
    echo "Usage: ./scripts/run-e2e-tests.sh [OPTIONS]"
    echo ""
    echo "Options:"
    echo "  -b, --browser BROWSER    Browser to use (chromium, firefox, webkit, all)"
    echo "  -s, --suite SUITE        Test suite to run (registration, purchase, governance, market)"
    echo "  -h, --headed             Run tests in headed mode"
    echo "  -d, --debug              Run tests in debug mode"
    echo "  -u, --ui                 Run tests in UI mode"
    echo "  -r, --report             Open HTML report after tests"
    echo "  --help                   Show this help message"
    echo ""
    echo "Examples:"
    echo "  ./scripts/run-e2e-tests.sh                           # Run all tests in chromium"
    echo "  ./scripts/run-e2e-tests.sh -b firefox -s registration # Run registration tests in firefox"
    echo "  ./scripts/run-e2e-tests.sh -u                        # Run tests in UI mode"
    echo "  ./scripts/run-e2e-tests.sh -d -s market              # Debug market tests"
    echo "  ./scripts/run-e2e-tests.sh -b all                    # Run tests in all browsers"
}

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        -b|--browser)
            BROWSER="$2"
            shift 2
            ;;
        -s|--suite)
            SUITE="$2"
            shift 2
            ;;
        -h|--headed)
            HEADED=true
            shift
            ;;
        -d|--debug)
            DEBUG=true
            shift
            ;;
        -u|--ui)
            UI=true
            shift
            ;;
        -r|--report)
            REPORT=true
            shift
            ;;
        --help)
            show_help
            exit 0
            ;;
        *)
            echo -e "${RED}Unknown option: $1${NC}"
            show_help
            exit 1
            ;;
    esac
done

# Build test command
CMD="npx playwright test"

# Add browser
if [ "$BROWSER" != "all" ]; then
    CMD="$CMD --project=$BROWSER"
fi

# Add suite
if [ -n "$SUITE" ]; then
    CMD="$CMD e2e/$SUITE"
fi

# Add headed mode
if [ "$HEADED" = true ]; then
    CMD="$CMD --headed"
fi

# Add debug mode
if [ "$DEBUG" = true ]; then
    CMD="$CMD --debug"
fi

# Add UI mode
if [ "$UI" = true ]; then
    CMD="$CMD --ui"
fi

# Print configuration
echo -e "${GREEN}=== E2E Test Configuration ===${NC}"
echo "Browser: $BROWSER"
echo "Suite: ${SUITE:-all}"
echo "Headed: $HEADED"
echo "Debug: $DEBUG"
echo "UI: $UI"
echo ""

# Check if dependencies are installed
if [ ! -d "node_modules" ]; then
    echo -e "${YELLOW}Installing dependencies...${NC}"
    npm install
fi

# Check if Playwright browsers are installed
if [ ! -d "node_modules/.cache/ms-playwright" ]; then
    echo -e "${YELLOW}Installing Playwright browsers...${NC}"
    npx playwright install --with-deps
fi

# Run tests
echo -e "${GREEN}Running tests...${NC}"
echo "Command: $CMD"
echo ""

eval $CMD
TEST_EXIT_CODE=$?

# Open report if requested
if [ "$REPORT" = true ] && [ $TEST_EXIT_CODE -eq 0 ]; then
    echo ""
    echo -e "${GREEN}Opening test report...${NC}"
    npx playwright show-report
fi

# Print summary
echo ""
if [ $TEST_EXIT_CODE -eq 0 ]; then
    echo -e "${GREEN}✓ Tests passed!${NC}"
else
    echo -e "${RED}✗ Tests failed!${NC}"
    echo ""
    echo "To view the report, run:"
    echo "  npx playwright show-report"
fi

exit $TEST_EXIT_CODE
