# Implementation Plan: Universal Co-Ownership Marketplace Platform

## Overview

This implementation plan breaks down the Universal Co-Ownership Marketplace Platform into discrete, manageable tasks. The platform will be built using Rust for backend services, Solana programs (Rust/Anchor) for on-chain ownership representation, React/Next.js for frontend, and React Native for mobile applications. The platform supports multi-chain payments (BTC, ETH, SOL) while using Solana for ownership token representation.

## MVP Scope

The MVP will focus on:
- Single asset type (real estate) to validate the model
- Solana mainnet for ownership tokens (SPL tokens)
- Multi-chain payment support: BTC, ETH, and SOL
- Basic governance (proposals and voting)
- Essential compliance (KYC/AML)
- Web application (mobile in Phase 2)

## Technology Stack

- **Backend**: Rust (Actix-web, Tokio, SQLx)
- **Blockchain**: Solana (Anchor framework)
- **Database**: PostgreSQL
- **Cache**: Redis
- **Message Queue**: RabbitMQ
- **Frontend**: React/Next.js with TypeScript
- **Testing**: Rust (cargo test, proptest), Solana (anchor test)

## Tasks

- [x] 1. Project Setup and Infrastructure
  - Initialize Rust workspace with backend and programs crates
  - Set up Cargo.toml with dependencies (actix-web, tokio, sqlx, serde)
  - Install Solana CLI and Anchor framework
  - Set up PostgreSQL database with initial schema
  - Configure Redis for caching
  - Set up RabbitMQ for message queuing
  - Configure development environment with Docker Compose
  - Set up CI/CD pipeline with GitHub Actions
  - Configure monitoring with Datadog and Sentry
  - _Requirements: Infrastructure foundation for all services_

- [x] 2. Database Schema and Models
  - [x] 2.1 Implement database migrations using sqlx-cli
    - Create users, wallet_addresses, assets, ownership_records tables
    - Create payments, proposals, votes tables
    - Create revenue_distributions, compliance_records tables
    - Add indexes for performance optimization
    - _Requirements: All requirements (data persistence)_
  
  - [x] 2.2 Create Rust data models and repositories
    - Implement User, Asset, Payment, Proposal structs with serde
    - Create repository pattern using sqlx for database access
    - Add query builders for complex queries
    - Implement error handling with thiserror and anyhow
    - _Requirements: All requirements (data access layer)_
  
  - [ ]* 2.3 Write unit tests for data models
    - Test model validation logic
    - Test repository CRUD operations
    - Test query builders with various filters
    - _Requirements: All requirements_

- [ ] 3. Solana Program Development
  - [x] 3.1 Implement OwnershipToken program (SPL Token with extensions)
    - Initialize Anchor project for ownership tokens
    - Create initialize_asset instruction
    - Implement mint_tokens instruction
    - Add transfer_with_restrictions instruction
    - Implement voting_power calculation
    - Add revenue_distribution instruction
    - Implement transfer restriction checks (holding period, accredited investor)
    - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5, 2.6, 2.7, 2.8_
  
  - [ ]* 3.2 Write property test for token minting accuracy
    - **Property 6: Token Minting Accuracy**
    - **Validates: Requirements 2.2, 2.4**
  
  - [ ]* 3.3 Write property test for transfer restrictions
    - **Property 8: Transfer Restriction Enforcement**
    - **Validates: Requirements 2.5**
  
  - [x] 3.4 Implement Escrow program for secondary market
    - Create create_sell_order instruction
    - Implement token locking mechanism using PDA
    - Add fill_buy_order instruction
    - Implement proceeds distribution
    - Add cancel_order instruction
    - _Requirements: 5.1, 5.2, 5.5, 5.6_
  
  - [ ]* 3.5 Write property test for escrow operations
    - **Property 24: Sell Order Creation and Escrow**
    - **Validates: Requirements 5.1, 5.2**
  
  - [x] 3.6 Implement Governance program
    - Create create_proposal instruction
    - Implement cast_vote instruction with snapshot
    - Add tally_votes instruction
    - Implement execute_proposal instruction
    - Add quorum checking logic
    - _Requirements: 6.1, 6.3, 6.4, 6.5, 6.6, 6.8, 6.9_
  
  - [ ]* 3.7 Write property test for voting power calculation
    - **Property 31: Voting Power Calculation**
    - **Validates: Requirements 6.3, 6.9**
  
  - [ ]* 3.8 Write property test for quorum determination
    - **Property 33: Quorum and Approval Determination**
    - **Validates: Requirements 6.5, 6.6**
  
  - [x] 3.9 Implement MultiSig program
    - Create submit_transaction instruction
    - Implement confirm_transaction instruction
    - Add execute_transaction instruction with threshold checking
    - Implement owner management instructions
    - _Requirements: 2.6, 6.8, 12.2_
  
  - [ ]* 3.10 Write property test for multisig authorization
    - **Property 9: Administrative Function Access Control**
    - **Validates: Requirements 2.6**
  
  - [x] 3.11 Implement program upgradeability
    - Use Solana program upgrade authority
    - Implement 48-hour timelock for upgrades
    - Add circuit breaker functionality
    - _Requirements: 12.1, 12.3, 12.5_
  
  - [ ]* 3.12 Write property test for upgrade timelock
    - **Property 56: Upgrade Timelock Enforcement**
    - **Validates: Requirements 12.3**
  
  - [ ]* 3.13 Run Anchor tests with proptest
    - Test total supply invariant
    - Test balance sum invariant
    - Run fuzzing tests for all instructions
    - _Requirements: 2.2, 2.3, 2.4, 2.5_


- [x] 4. Checkpoint - Solana Programs Deployed and Tested
  - Deploy programs to Solana devnet
  - Run all unit and property tests
  - Verify program size optimization
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 5. User Service Implementation (Rust)
  - [x] 5.1 Implement user registration endpoint
    - Create POST /api/users/register endpoint using Actix-web
    - Validate email and wallet address
    - Verify Solana wallet signature using ed25519-dalek
    - Store user in PostgreSQL using sqlx
    - _Requirements: 4.1_
  
  - [ ]* 5.2 Write property test for registration validation
    - **Property 18: Registration Requirements**
    - **Validates: Requirements 4.1**
  
  - [x] 5.3 Implement authentication service
    - Create JWT token generation using jsonwebtoken crate
    - Implement wallet signature verification
    - Add session management with Redis
    - Create authentication middleware
    - _Requirements: 4.1, 4.8_
  
  - [ ]* 5.4 Write property test for wallet signature verification
    - **Property 23: Wallet Ownership Verification**
    - **Validates: Requirements 4.8**
  
  - [x] 5.5 Implement user profile endpoints
    - Create GET /api/users/:id endpoint
    - Create PATCH /api/users/:id endpoint
    - Add wallet address management endpoints
    - Implement portfolio retrieval endpoint
    - _Requirements: User management_
  
  - [ ]* 5.6 Write unit tests for user service
    - Test registration with invalid inputs
    - Test authentication flow
    - Test profile updates
    - _Requirements: 4.1, 4.8_

- [ ] 6. Compliance Service Implementation (Rust)
  - [x] 6.1 Integrate KYC provider (Sumsub)
    - Set up Sumsub HTTP client using reqwest
    - Create KYC initiation endpoint
    - Implement webhook handler for KYC results
    - Store KYC verification records
    - _Requirements: 4.2, 4.3_
  
  - [x] 6.2 Integrate AML provider (Chainalysis)
    - Set up Chainalysis API client using reqwest
    - Implement AML screening function
    - Create risk level assessment logic
    - Store AML screening results
    - _Requirements: 4.4, 4.5_
  
  - [ ]* 6.3 Write property test for high-risk user blocking
    - **Property 20: High-Risk User Blocking**
    - **Validates: Requirements 4.5**
  
  - [x] 6.4 Implement jurisdiction determination
    - Create IP geolocation service using maxminddb
    - Implement jurisdiction rules engine
    - Load compliance rules from database
    - Create jurisdiction-specific validation
    - _Requirements: 15.1, 15.2_
  
  - [ ]* 6.5 Write property test for jurisdiction rule application
    - **Property 65: Jurisdiction Rule Application**
    - **Validates: Requirements 15.2**
  
  - [x] 6.6 Implement compliance record retention
    - Create automated record archival
    - Implement 7-year retention policy
    - Add 10-year audit trail retention
    - _Requirements: 4.6, 15.8_
  
  - [ ]* 6.7 Write property test for record retention
    - **Property 21: Compliance Record Retention**
    - **Validates: Requirements 4.6**
  
  - [x] 6.8 Implement sanctions screening
    - Integrate OFAC sanctions list
    - Create screening function for registration
    - Add screening for transactions
    - Implement blocking logic
    - _Requirements: 15.7_
  
  - [ ]* 6.9 Write property test for sanctions screening
    - **Property 67: Sanctions Screening**
    - **Validates: Requirements 15.7**

- [ ] 7. Asset Service Implementation (Rust)
  - [x] 7.1 Implement asset listing creation
    - Create POST /api/assets endpoint
    - Validate asset data completeness
    - Validate fraction structure sums to 100%
    - Store asset in database
    - _Requirements: 1.1, 1.3_
  
  - [ ]* 7.2 Write property test for fraction completeness
    - **Property 1: Fraction Structure Completeness**
    - **Validates: Requirements 1.3**
  
  - [ ]* 7.3 Write property test for required field validation
    - **Property 2: Required Field Validation**
    - **Validates: Requirements 1.1**
  
  - [x] 7.4 Implement document upload service
    - Create POST /api/assets/:id/documents endpoint
    - Validate file formats (PDF, DOCX, JPG, PNG)
    - Encrypt documents using aes-gcm
    - Upload to IPFS using ipfs-api
    - Store document references in database
    - _Requirements: 1.2_
  
  - [ ]* 7.5 Write property test for document format validation
    - **Property 3: Document Format Validation**
    - **Validates: Requirements 1.2**
  
  - [x] 7.6 Implement asset verification workflow
    - Create verification request function
    - Integrate with third-party verification service
    - Implement verification status tracking
    - Add verification report publishing
    - _Requirements: 1.4, 13.1, 13.2, 13.3_
  
  - [ ]* 7.7 Write property test for verification requirements
    - **Property 58: Verification Report Requirement**
    - **Validates: Requirements 13.1**
  
  - [x] 7.8 Implement SPV creation coordination
    - Create SPV entity creation request
    - Integrate with legal service provider
    - Store SPV details in database
    - Link SPV to asset
    - _Requirements: 1.5_
  
  - [x] 7.9 Implement listing fee calculation and charging
    - Create fee calculation function based on valuation
    - Implement payment collection
    - Add listing publication after payment
    - _Requirements: 1.6, 1.7_
  
  - [ ]* 7.10 Write property test for listing fee calculation
    - **Property 5: Listing Fee Calculation**
    - **Validates: Requirements 1.6, 1.7**
  
  - [x] 7.11 Implement asset search and filtering
    - Create GET /api/assets endpoint with filters
    - Add pagination support
    - Implement sorting options
    - Add full-text search using PostgreSQL
    - _Requirements: Asset discovery_

- [x] 8. Checkpoint - Core Services Operational
  - Test user registration and KYC flow
  - Test asset listing creation
  - Verify compliance checks working
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 9. Oracle Integration (Rust)
  - [x] 9.1 Integrate Pyth Network for Solana
    - Set up Pyth Solana client using pyth-sdk-solana
    - Create price query function for SOL/USD
    - Implement price caching with 60-second expiration
    - _Requirements: 10.1, 10.5_
  
  - [x] 9.2 Integrate Chainlink for Ethereum prices
    - Set up Chainlink HTTP client for ETH/USD
    - Create price query function
    - Implement fallback logic
    - _Requirements: 10.1_
  
  - [x] 9.3 Integrate Bitcoin price feeds
    - Set up multiple BTC/USD price sources (CoinGecko, Binance, Kraken)
    - Create price query function
    - Implement fallback logic
    - _Requirements: 10.1_
  
  - [x] 9.4 Implement multi-oracle price aggregation
    - Create function to query 3+ oracles per chain
    - Implement median calculation
    - Add divergence detection (>5% threshold)
    - Implement manual review flagging
    - _Requirements: 10.2, 10.3, 10.4_
  
  - [ ]* 9.5 Write property test for multi-oracle aggregation
    - **Property 47: Multi-Oracle Price Aggregation**
    - **Validates: Requirements 10.2, 10.3**
  
  - [ ]* 9.6 Write property test for divergence detection
    - **Property 48: Oracle Price Divergence Detection**
    - **Validates: Requirements 10.4**
  
  - [x] 9.7 Implement price history storage
    - Create price_history table
    - Store all oracle queries
    - Add retrieval functions for audits
    - _Requirements: 10.7_
  
  - [x] 9.8 Implement oracle failure handling
    - Add circuit breaker for oracle calls
    - Implement payment processing pause
    - Add administrator alerts
    - _Requirements: 10.8_
  
  - [ ]* 9.9 Write property test for oracle failure handling
    - **Property 51: Oracle Failure Handling**
    - **Validates: Requirements 10.8**

- [ ] 10. Multi-Chain Payment Service Implementation (Rust)
  - [x] 10.1 Implement Solana payment monitoring
    - Create Solana RPC client using solana-client
    - Generate unique payment addresses (derived PDAs)
    - Monitor addresses for incoming SOL/USDC transfers
    - Detect transactions and store signature
    - _Requirements: 3.2, 3.3_
  
  - [x] 10.2 Implement Ethereum payment monitoring
    - Create Ethereum RPC client using ethers-rs
    - Generate unique payment addresses
    - Monitor addresses for incoming ETH/USDC transfers
    - Detect transactions and store tx hash
    - _Requirements: 3.2, 3.3_
  
  - [x] 10.3 Implement Bitcoin payment monitoring
    - Create Bitcoin RPC client using bitcoincore-rpc
    - Generate unique payment addresses (HD wallet derivation)
    - Monitor addresses for incoming BTC transfers
    - Detect transactions and store tx hash
    - _Requirements: 3.2, 3.3_
  
  - [ ]* 10.4 Write property test for address uniqueness
    - **Property 13: Payment Address Uniqueness**
    - **Validates: Requirements 3.2**
  
  - [x] 10.5 Implement price conversion display
    - Create function to calculate BTC, ETH, SOL, and USDC amounts
    - Query oracles for current prices
    - Display amounts with 1% tolerance
    - Store price snapshot with payment
    - _Requirements: 3.1_
  
  - [ ]* 10.6 Write property test for price conversion accuracy
    - **Property 12: Price Conversion Accuracy**
    - **Validates: Requirements 3.1**
  
  - [x] 10.7 Implement finality confirmation
    - Create confirmation counter for each chain (6 blocks BTC, 32 blocks ETH, 32 slots SOL)
    - Implement finality checking logic
    - Update payment status when finality reached
    - _Requirements: 3.4_
  
  - [ ]* 10.8 Write property test for finality confirmation
    - **Property 14: Finality Confirmation**
    - **Validates: Requirements 3.4**
  
  - [x] 10.9 Implement payment verification
    - Verify payment amount against oracle price at initiation time
    - Check if amount is sufficient
    - Handle insufficient payments with refund
    - _Requirements: 3.5, 3.6_
  
  - [ ]* 10.10 Write property test for insufficient payment refund
    - **Property 16: Insufficient Payment Refund**
    - **Validates: Requirements 3.6**
  
  - [x] 10.11 Implement token transfer coordination
    - Call Solana OwnershipToken program to transfer tokens
    - Record transaction in compliance database
    - Update ownership records
    - Send confirmation to user
    - _Requirements: 3.7, 3.8_
  
  - [ ]* 10.12 Write property test for payment-to-token flow
    - **Property 15: Payment Verification and Token Transfer**
    - **Validates: Requirements 3.5, 3.7, 3.8**
  
  - [x] 10.13 Implement double-spend prevention
    - Lock fractions during payment processing
    - Check lock status before generating payment address
    - Release lock on payment completion or expiration
    - _Requirements: 3.9_
  
  - [ ]* 10.14 Write property test for double-spend prevention
    - **Property 17: Double-Spend Prevention**
    - **Validates: Requirements 3.9**

- [x] 11. Checkpoint - Multi-Chain Payment Processing Working
  - Test end-to-end payment flow for BTC, ETH, and SOL on testnets
  - Verify oracle integration for all chains
  - Test finality confirmation for each chain
  - Verify token transfer after payment
  - Ensure all tests pass, ask the user if questions arise.
![alt text](image.png)
- [ ] 12. Governance Service Implementation (Rust)
  - [x] 12.1 Implement proposal creation
    - Create POST /api/proposals endpoint
    - Validate proposal format
    - Call Solana Governance program to create proposal 
    - Store proposal in database
    - _Requirements: 6.1_
  
  - [ ]* 12.2 Write property test for proposal format validation
    - **Property 29: Proposal Format Validation**
    - **Validates: Requirements 6.1**
  
  - [x] 12.3 Implement proposal notification
    - Query all co-owners of asset from Solana
    - Send notifications via email and push
    - Track notification delivery
    - _Requirements: 6.2_
  
  - [ ]* 12.4 Write property test for proposal notification
    - **Property 30: Proposal Notification**
    - **Validates: Requirements 6.2**
  
  - [x] 12.5 Implement voting mechanism
    - Create POST /api/proposals/:id/vote endpoint
    - Calculate voting power from token snapshot
    - Submit vote to Governance program
    - Record vote in database
    - _Requirements: 6.3, 6.4, 6.9_
  
  - [ ]* 12.6 Write property test for vote recording
    - **Property 32: Vote Recording**
    - **Validates: Requirements 6.4**
  
  - [x] 12.7 Implement vote tallying
    - Create background job to tally votes after voting period
    - Query votes from Solana
    - Calculate quorum and approval
    - Update proposal status
    - _Requirements: 6.5, 6.6_
  
  - [x] 12.8 Implement proposal execution
    - Create POST /api/proposals/:id/execute endpoint
    - Verify proposal is approved
    - Execute via MultiSig program
    - Mark proposal as executed
    - _Requirements: 6.8_
  
  - [ ]* 12.9 Write property test for execution authorization
    - **Property 34: Proposal Execution Authorization**
    - **Validates: Requirements 6.8**

- [ ] 13. Secondary Market Implementation (Rust)
  - [x] 13.1 Implement sell order creation
    - Create POST /api/market/orders endpoint
    - Validate seller owns tokens
    - Call Escrow program to lock tokens
    - Store order in database
    - _Requirements: 5.1, 5.2_
  
  - [x] 13.2 Implement buy order fulfillment
    - Create POST /api/market/orders/:id/buy endpoint
    - Verify buyer KYC status
    - Process payment (reuse multi-chain payment service)
    - Call Escrow program to release tokens
    - Distribute payment to seller minus fees
    - _Requirements: 5.3, 5.4, 5.5, 5.6_
  
  - [ ]* 13.3 Write property test for buyer eligibility
    - **Property 25: Buyer Eligibility Verification**
    - **Validates: Requirements 5.3**
  
  - [ ]* 13.4 Write property test for escrow release
    - **Property 26: Escrow Release and Payment Distribution**
    - **Validates: Requirements 5.5, 5.6**
  
  - [x] 13.5 Implement transfer restriction checking
    - Query Solana program for restrictions
    - Validate holding period
    - Validate accredited investor requirements
    - Block restricted transfers
    - _Requirements: 5.7_
  
  - [ ]* 13.6 Write property test for transfer restrictions
    - **Property 27: Transfer Restriction Enforcement in Secondary Market**
    - **Validates: Requirements 5.7**
  
  - [x] 13.7 Implement DAO membership updates
    - Update ownership_records table after trade
    - Recalculate ownership percentages
    - Update voting power
    - _Requirements: 5.8_
  
  - [ ]* 13.8 Write property test for membership updates
    - **Property 28: DAO Membership Update**
    - **Validates: Requirements 5.8**

- [ ] 14. Revenue Distribution Implementation (Rust)
  - [x] 14.1 Implement revenue recording
    - Create POST /api/assets/:id/revenue endpoint
    - Validate revenue amount
    - Store in revenue_distributions table
    - _Requirements: 8.1_
  
  - [x] 14.2 Implement distribution calculation
    - Create background job for distribution periods
    - Calculate each co-owner's share proportionally
    - Deduct maintenance fees and platform fees
    - _Requirements: 8.2, 8.3_
  
  - [ ]* 14.3 Write property test for revenue share calculation
    - **Property 39: Revenue Share Calculation**
    - **Validates: Requirements 8.2, 8.3, 8.4**
  
  - [x] 14.4 Implement distribution transfer
    - Call OwnershipToken program revenue_distribution instruction
    - Transfer USDC to co-owners on Solana
    - Emit events and send notifications
    - _Requirements: 8.4, 8.5, 8.6_
  
  - [x] 14.5 Implement accounting transparency
    - Create GET /api/assets/:id/accounting endpoint
    - Display all revenue, fees, and distributions
    - Make accessible to all co-owners
    - _Requirements: 8.7_
  
  - [ ]* 14.6 Write property test for accounting transparency
    - **Property 41: Revenue Accounting Transparency**
    - **Validates: Requirements 8.1, 8.7**

- [x] 15. Checkpoint - Core Marketplace Features Complete
  - Test governance proposal and voting
  - Test secondary market trading
  - Test revenue distribution
  - Verify all integrations working
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 16. Usage Rights Implementation (Rust)
  - [x] 16.1 Implement usage scheduling
    - Create usage_bookings table
    - Create POST /api/assets/:id/bookings endpoint
    - Verify ownership percentage meets threshold
    - Check for scheduling conflicts
    - _Requirements: 7.1, 7.2, 7.3_
  
  - [ ]* 16.2 Write property test for usage eligibility
    - **Property 35: Usage Eligibility Verification**
    - **Validates: Requirements 7.2**
  
  - [ ]* 16.3 Write property test for conflict detection
    - **Property 36: Scheduling Conflict Detection**
    - **Validates: Requirements 7.3**
  
  - [x] 16.4 Implement usage day allocation
    - Calculate annual usage days per co-owner
    - Track used vs available days
    - Enforce allocation limits
    - _Requirements: 7.6_
  
  - [ ]* 16.5 Write property test for usage day allocation
    - **Property 37: Usage Day Allocation**
    - **Validates: Requirements 7.6**
  
  - [x] 16.6 Implement booking cancellation
    - Create DELETE /api/bookings/:id endpoint
    - Check cancellation window
    - Release time slot
    - Process refunds if applicable
    - _Requirements: 7.8_
  
  - [ ]* 16.7 Write property test for cancellation
    - **Property 38: Cancellation and Slot Release**
    - **Validates: Requirements 7.8**

- [ ] 17. Analytics Service Implementation (Rust)
  - [x] 17.1 Implement portfolio valuation
    - Create GET /api/users/:id/portfolio endpoint
    - Calculate total portfolio value using oracle prices
    - Calculate per-asset values
    - _Requirements: 16.1, 16.2_
  
  - [ ]* 17.2 Write property test for portfolio valuation
    - **Property 69: Portfolio Valuation Accuracy**
    - **Validates: Requirements 16.1, 16.2**
  
  - [x] 17.3 Implement performance metrics
    - Calculate ROI per asset
    - Calculate yield and appreciation
    - Display historical performance charts
    - _Requirements: 16.3, 16.4_
  
  - [ ]* 17.4 Write property test for ROI calculation
    - **Property 70: ROI Calculation**
    - **Validates: Requirements 16.4**
  
  - [x] 17.5 Implement income tracking
    - Automatically update on revenue distributions
    - Track cumulative income per asset
    - _Requirements: 16.5_
  
  - [ ]* 17.6 Write property test for income tracking
    - **Property 71: Income Tracking Update**
    - **Validates: Requirements 16.5**
  
  - [x] 17.7 Implement CSV export
    - Create GET /api/users/:id/transactions/export endpoint
    - Generate valid CSV with all transactions
    - Include headers and proper formatting
    - _Requirements: 16.7_
  
  - [ ]* 17.8 Write property test for CSV export validity
    - **Property 72: CSV Export Validity**
    - **Validates: Requirements 16.7**

- [ ] 18. Frontend Web Application (Next.js/TypeScript)
  - [x] 18.1 Set up Next.js project structure
    - Initialize Next.js with TypeScript
    - Configure Tailwind CSS
    - Set up routing structure
    - Configure environment variables
    - _Requirements: Frontend foundation_
  
  - [x] 18.2 Implement wallet connection
    - Integrate Solana Wallet Adapter
    - Support Phantom, Solflare, and other Solana wallets
    - Implement wallet signature for authentication
    - Store JWT token
    - _Requirements: User authentication_
  
  - [x] 18.3 Implement user registration and KYC flow
    - Create registration form
    - Integrate Sumsub KYC widget
    - Display KYC status
    - Handle KYC completion
    - _Requirements: 4.1, 4.2, 4.3_
  
  - [x] 18.4 Implement asset discovery page
    - Create asset listing grid
    - Implement search and filters
    - Add pagination
    - Display asset cards with key info
    - _Requirements: Asset discovery_
  
  - [x] 18.5 Implement asset detail page
    - Display full asset information
    - Show ownership distribution
    - Display verification status
    - Show available fractions
    - Add purchase button
    - _Requirements: Asset viewing_
  
  - [x] 18.6 Implement multi-chain purchase flow
    - Create purchase modal with chain selection (BTC, ETH, SOL)
    - Display payment options and amounts for each chain
    - Show payment address and QR code
    - Monitor payment status
    - Display confirmation on completion
    - _Requirements: 3.1, 3.2, 3.3, 3.7_
  
  - [x] 18.7 Implement portfolio dashboard
    - Display owned assets
    - Show total portfolio value
    - Display performance metrics
    - Show revenue received
    - _Requirements: 16.1, 16.2, 16.3, 16.4, 16.5_
  
  - [x] 18.8 Implement governance interface
    - Display active proposals
    - Show proposal details
    - Implement voting interface
    - Display voting results
    - Show proposal history
    - _Requirements: 6.1, 6.2, 6.3, 6.4, 6.5_
  
  - [x] 18.9 Implement secondary market interface
    - Display order book
    - Create sell order form
    - Implement buy order flow
    - Show trade history
    - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5_
  
  - [ ]* 18.10 Write E2E tests for critical flows
    - Test registration and KYC flow
    - Test multi-chain asset purchase flow
    - Test governance voting flow
    - Test secondary market trading
    - _Requirements: All user-facing requirements_

- [x] 19. Checkpoint - MVP Feature Complete
  - Test all features end-to-end
  - Verify frontend-backend integration
  - Test on devnet with real wallets
  - Conduct user acceptance testing
  - Ensure all tests pass, ask the user if questions arise.

- [ ] 20. Security Hardening
  - [x] 20.1 Conduct Solana program audit
    - Engage third-party auditor (OtterSec, Neodyme)
    - Address all findings
    - Implement recommended fixes
    - _Requirements: 12.4_
  
  - [x] 20.2 Implement rate limiting
    - Add rate limiting middleware using actix-governor
    - Configure limits per endpoint
    - Implement IP-based throttling
    - _Requirements: Security_
  
  - [x] 20.3 Implement input sanitization
    - Add validation middleware
    - Sanitize all user inputs
    - Prevent SQL injection using parameterized queries
    - Prevent XSS attacks
    - _Requirements: Security_
  
  - [x] 20.4 Implement API authentication
    - Add JWT verification middleware
    - Implement token refresh logic
    - Add role-based access control
    - _Requirements: Security_
  
  - [x] 20.5 Set up bug bounty program
    - Create Immunefi program
    - Define scope and rewards
    - Set up disclosure process
    - _Requirements: 12.7_

- [ ] 21. Deployment and Monitoring
  - [x] 21.1 Deploy Solana programs to mainnet
    - Deploy OwnershipToken program
    - Deploy Escrow program
    - Deploy Governance program
    - Deploy MultiSig program
    - Verify programs on Solana Explorer
    - _Requirements: Solana program deployment_
  
  - [x] 21.2 Deploy Rust backend services
    - Set up AWS infrastructure (ECS, RDS, ElastiCache)
    - Build and deploy Rust services as Docker containers
    - Configure load balancers
    - Set up auto-scaling
    - _Requirements: Backend deployment_
  
  - [x] 21.3 Deploy frontend application
    - Build production bundle
    - Deploy to Vercel or AWS CloudFront
    - Configure CDN
    - Set up SSL certificates
    - _Requirements: Frontend deployment_
  
  - [x] 21.4 Configure monitoring and alerting
    - Set up Datadog dashboards
    - Configure error tracking with Sentry
    - Set up uptime monitoring
    - Configure alert rules
    - Monitor Solana program logs
    - _Requirements: Monitoring_
  
  - [x] 21.5 Set up backup and disaster recovery
    - Configure database backups
    - Set up IPFS pinning service
    - Document recovery procedures
    - Test recovery process
    - _Requirements: Data protection_

- [x] 22. Final Checkpoint - Production Ready
  - Conduct final security review
  - Perform load testing
  - Verify all monitoring in place
  - Complete documentation
  - Obtain legal and compliance sign-off
  - Ensure all tests pass, ask the user if questions arise.

## Phase 2: Asset Damage Liability System

- [x] 23. Damage Reporting Implementation (Rust)
  - [x] 23.1 Create database schema for damage system
    - Create damage_reports table with 4 types, 4 severities, 5 statuses
    - Create damage_investigations table with evidence tracking
    - Create damage_liability_allocations table with payment tracking
    - Create security_deposits table with booking linkage
    - Add 15+ indexes for query optimization
    - _Requirements: 21.1, 21.2, 21.3, 21.7_
  
  - [x] 23.2 Implement damage data models
    - Create DamageReport, DamageInvestigation, LiabilityAllocation structs
    - Implement DamageType, DamageSeverity, DamageStatus enums
    - Add SecurityDeposit model with DepositStatus enum
    - Implement Create/Update variants for all entities
    - _Requirements: 21.1, 21.2, 21.3_
  
  - [x] 23.3 Create damage repository layer
    - Implement damage report CRUD operations
    - Add investigation management methods
    - Create liability allocation queries
    - Implement security deposit operations
    - Add asset damage statistics queries
    - _Requirements: 21.1, 21.5, 21.8_
  
  - [x] 23.4 Build damage reporting service
    - Implement damage report submission with validation
    - Add automatic severity classification from cost
    - Create stakeholder notification system
    - Implement status workflow management
    - Add photo storage integration with IPFS
    - _Requirements: 21.1, 21.2, 21.3, 21.4, 21.7_
  
  - [ ]* 23.5 Write property test for severity classification
    - **Property 90: Severity Auto-Classification**
    - **Validates: Requirements 21.3**
  
  - [x] 23.6 Implement investigation workflow
    - Create investigation initiation endpoint
    - Add evidence collection methods
    - Implement investigation completion logic
    - Link investigations to damage reports
    - _Requirements: 21.6, 21.7_
  
  - [x] 23.7 Create damage API handlers
    - POST /api/damage/reports - Submit damage report
    - GET /api/damage/reports/{id} - Get report details
    - PUT /api/damage/reports/{id} - Update report
    - GET /api/damage/assets/{id}/reports - Get asset reports
    - GET /api/damage/assets/{id}/statistics - Get statistics
    - POST /api/damage/reports/{id}/investigation - Start investigation
    - _Requirements: 21.1, 21.5, 21.8_
  
  - [ ]* 23.8 Write unit tests for damage reporting
    - Test damage report validation
    - Test severity classification
    - Test status transitions
    - Test notification delivery
    - _Requirements: 21.1, 21.2, 21.3, 21.4_

- [x] 24. Liability Scoring Algorithm (Rust)
  - [x] 24.1 Implement liability scoring service
    - Create core scoring calculation method
    - Implement weighted factor aggregation (40/30/20/10)
    - Add confidence level determination
    - Generate reasoning explanations
    - _Requirements: 22.1, 22.2, 22.3, 22.4, 22.5_
  
  - [ ]* 24.2 Write property test for liability score calculation
    - **Property 91: Liability Score Calculation**
    - **Validates: Requirements 22.1-22.5**
  
  - [x] 24.3 Implement temporal proximity analysis
    - Calculate hours since last booking
    - Identify most recent user
    - Detect overlapping bookings
    - Apply temporal scoring algorithm
    - _Requirements: 22.2_
  
  - [x] 24.4 Build evidence strength assessment
    - Analyze photo count and quality
    - Evaluate investigation notes completeness
    - Count evidence items
    - Calculate evidence confidence score
    - _Requirements: 22.3_
  
  - [x] 24.5 Create pattern history evaluation
    - Query user's historical damage reports
    - Analyze asset's damage frequency
    - Identify repeat offenders
    - Calculate pattern risk score
    - _Requirements: 22.4_
  
  - [x] 24.6 Implement liability type recommendation
    - Apply score thresholds (≥70, 40-69, <40)
    - Consider overlapping bookings
    - Recommend Full/Shared/Collective liability
    - Generate allocation percentages
    - _Requirements: 22.6, 22.7, 22.8_
  
  - [ ]* 24.7 Write property test for liability recommendation
    - **Property 92: Liability Type Recommendation**
    - **Validates: Requirements 22.6, 22.7, 22.8**
  
  - [x] 24.8 Create evidence analysis service
    - Implement photo analysis methods
    - Add investigation notes parsing
    - Calculate evidence confidence
    - Integrate with liability scoring
    - _Requirements: 22.3_
  
  - [x] 24.9 Build background liability calculator job
    - Create scheduled job (every 15 minutes)
    - Process assessed damage reports
    - Calculate liability scores automatically
    - Update investigation records
    - _Requirements: 22.1_
  
  - [x] 24.10 Add liability scoring API endpoints
    - POST /api/damage/reports/{id}/calculate-liability - Calculate score
    - GET /api/damage/reports/{id}/liability-recommendations - Get recommendations
    - POST /api/damage/reports/{id}/recalculate-liability - Recalculate
    - _Requirements: 22.1, 22.9, 22.10_
  
  - [ ]* 24.11 Write integration tests for liability scoring
    - Test end-to-end scoring workflow
    - Test recommendation generation
    - Test background job processing
    - Test manual override functionality
    - _Requirements: 22.1-22.10_

- [x] 25. Security Deposit Management (Rust)
  - [x] 25.1 Implement deposit calculation service
    - Create dynamic deposit formula
    - Integrate user risk score from Phase 1
    - Factor in asset value and booking duration
    - Apply seasonal adjustments
    - _Requirements: 23.1_
  
  - [x] 25.2 Build deposit lifecycle management
    - Implement deposit hold on booking start
    - Create automatic release after 72 hours
    - Add manual release for administrators
    - Track deposit status transitions
    - _Requirements: 23.2, 23.3_
  
  - [x] 25.3 Create deposit application logic
    - Implement automatic application to damage costs
    - Handle full coverage scenario (apply + refund excess)
    - Handle partial coverage (apply + create payment plan)
    - Update liability allocation payment status
    - _Requirements: 23.4, 23.5, 23.6_
  
  - [ ]* 25.4 Write property test for deposit application
    - **Property 93: Security Deposit Application**
    - **Validates: Requirements 23.4, 23.5, 23.6**
  
  - [ ]* 25.5 Write property test for deposit release timing
    - **Property 94: Deposit Release Timing**
    - **Validates: Requirements 23.3**
  
  - [x] 25.6 Integrate multi-chain deposit payments
    - Support BTC, ETH, SOL, USDC deposits
    - Reuse multi-chain payment service from Task 10
    - Generate unique deposit addresses
    - Monitor deposit transactions
    - _Requirements: 23.7_
  
  - [x] 25.7 Implement deposit refund processing
    - Create refund transaction on original chain
    - Record refund transaction hash
    - Update deposit status to REFUNDED
    - Send refund confirmation notification
    - _Requirements: 23.3, 23.5_
  
  - [x] 25.8 Add deposit API endpoints
    - POST /api/damage/deposits - Create deposit
    - GET /api/damage/deposits/booking/{id} - Get booking deposit
    - POST /api/damage/deposits/{id}/apply - Apply to damage
    - POST /api/damage/deposits/{id}/release - Release deposit
    - _Requirements: 23.2, 23.3, 23.4_
  
  - [ ]* 25.9 Write unit tests for deposit management
    - Test deposit calculation
    - Test hold and release logic
    - Test application scenarios
    - Test refund processing
    - _Requirements: 23.1-23.8_

- [x] 26. Checkpoint - Damage Liability System Complete
  - Test complete damage reporting workflow
  - Verify liability scoring accuracy
  - Test security deposit lifecycle
  - Validate integration with booking system
  - Ensure all tests pass, ask the user if questions arise.

## Notes

- Tasks marked with `*` are optional property-based tests that can be skipped for faster MVP delivery
- Each task references specific requirements for traceability
- Checkpoints ensure incremental validation and provide natural break points
- Property tests validate universal correctness properties from the design document
- Unit tests validate specific examples and edge cases
- The implementation uses Rust for backend (performance, safety) and Solana for ownership tokens (low fees, high throughput)
- Multi-chain payment support (BTC, ETH, SOL) provides flexibility while Solana handles ownership representation
- Solana programs should be deployed to devnet first and thoroughly tested before mainnet deployment
- All external service integrations (KYC, oracles, etc.) should have fallback mechanisms
- Security is prioritized throughout with audits, testing, and monitoring
- Use Anchor framework for Solana program development (safety, testing, IDL generation)
- Use proptest for property-based testing in Rust
- Use cargo-audit for dependency vulnerability scanning
