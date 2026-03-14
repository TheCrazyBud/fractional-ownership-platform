#!/bin/bash

# Test runner script for Co-Ownership Marketplace

set -e

echo "Running Co-Ownership Marketplace Tests"
echo "======================================="
echo ""

# Colors
GREEN='\033[0;32m'
RED='\033[0;31m'
NC='\033[0m'

# Run Rust tests
echo "Running Rust tests..."
if cargo test --workspace --verbose; then
    echo -e "${GREEN}✓ Rust tests passed${NC}"
else
    echo -e "${RED}✗ Rust tests failed${NC}"
    exit 1
fi

echo ""

# Run Anchor tests
echo "Running Anchor tests..."
if anchor test; then
    echo -e "${GREEN}✓ Anchor tests passed${NC}"
else
    echo -e "${RED}✗ Anchor tests failed${NC}"
    exit 1
fi

echo ""
echo -e "${GREEN}All tests passed!${NC}"
