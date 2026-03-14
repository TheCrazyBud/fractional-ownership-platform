#!/bin/bash

# Deployment script for Solana programs

set -e

echo "Deploying Co-Ownership Marketplace Solana Programs"
echo "==================================================="
echo ""

# Check if cluster is specified
CLUSTER=${1:-devnet}

echo "Target cluster: $CLUSTER"
echo ""

# Verify Solana configuration
echo "Current Solana configuration:"
solana config get
echo ""

# Check balance
BALANCE=$(solana balance | cut -d' ' -f1)
echo "Current balance: $BALANCE SOL"

if (( $(echo "$BALANCE < 5" | bc -l) )); then
    echo "Warning: Low balance. You may need more SOL for deployment."
    if [ "$CLUSTER" = "devnet" ]; then
        echo "Requesting airdrop..."
        solana airdrop 2 || echo "Airdrop failed. Please try again later."
    fi
fi

echo ""

# Build programs
echo "Building programs..."
anchor build --verifiable
echo "Build complete!"
echo ""

# Deploy programs
echo "Deploying programs to $CLUSTER..."
anchor deploy --provider.cluster $CLUSTER

echo ""
echo "Deployment complete!"
echo ""
echo "Program IDs:"
anchor keys list
