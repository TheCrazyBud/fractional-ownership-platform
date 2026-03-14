# Design Document: Universal Co-Ownership Marketplace Platform

## Overview

The Universal Co-Ownership Marketplace Platform is a production-ready system enabling fractional ownership of diverse assets through blockchain technology. The platform bridges on-chain ownership representation with real-world legal structures while supporting multi-chain payments (BTC, ETH, SOL), secondary market trading, and decentralized governance.

### Core Architecture Principles

1. **Chain-Agnostic Design**: Ownership tracking independent of payment chains
2. **Legal-Technical Bridge**: SPV structures mapping on-chain tokens to real-world ownership
3. **Security-First**: Multi-signature controls, formal verification, and circuit breakers
4. **Compliance-Native**: Jurisdiction-aware rules engine with automated reporting
5. **Scalability**: Layer 2 solutions and off-chain computation for high throughput
6. **Modularity**: Microservices architecture enabling independent scaling and updates

### Technology Stack

- **Frontend**: React/Next.js (web), React Native (mobile)
- **Backend**: Node.js/TypeScript microservices, PostgreSQL, Redis
- **Blockchain**: Ethereum (primary), Polygon (L2), Solana (alternative)
- **Smart Contracts**: Solidity (EVM), Rust (Solana)
- **Oracles**: Chainlink, Pyth Network
- **Indexing**: The Graph, custom indexers
- **Storage**: IPFS (documents), AWS S3 (encrypted backups)
- **KYC/AML**: Sumsub, Chainalysis
- **Payment Processing**: Custom multi-chain listeners
- **Message Queue**: RabbitMQ for async processing
- **Monitoring**: Datadog, Sentry, custom blockchain monitors


## Architecture

### System Architecture Diagram

```mermaid
graph TB
    subgraph "Frontend Layer"
        WebApp[Web Application]
        MobileApp[Mobile Apps]
        WalletConnect[Wallet Integrations]
    end
    
    subgraph "API Gateway"
        Gateway[API Gateway + Load Balancer]
        Auth[Authentication Service]
    end
    
    subgraph "Backend Services"
        AssetService[Asset Service]
        PaymentService[Payment Service]
        GovernanceService[Governance Service]
        ComplianceService[Compliance Service]
        UserService[User Service]
        NotificationService[Notification Service]
        AnalyticsService[Analytics Service]
    end
    
    subgraph "Blockchain Layer"
        EthContracts[Ethereum Smart Contracts]
        SolContracts[Solana Programs]
        BTCListener[Bitcoin Listener]
        Indexers[Blockchain Indexers]
    end
    
    subgraph "External Services"
        Oracles[Price Oracles]
        KYC[KYC/AML Providers]
        Custody[Custody Partners]
        Insurance[Insurance Providers]
    end
    
    subgraph "Data Layer"
        PostgreSQL[(PostgreSQL)]
        Redis[(Redis Cache)]
        IPFS[IPFS Storage]
        MessageQueue[RabbitMQ]
    end
    
    WebApp --> Gateway
    MobileApp --> Gateway
    Gateway --> Auth
    Gateway --> AssetService
    Gateway --> PaymentService
    Gateway --> GovernanceService
    Gateway --> ComplianceService
    
    AssetService --> PostgreSQL
    AssetService --> IPFS
    AssetService --> MessageQueue
    
    PaymentService --> EthContracts
    PaymentService --> SolContracts
    PaymentService --> BTCListener
    PaymentService --> Oracles
    
    GovernanceService --> EthContracts
    GovernanceService --> Indexers
    
    ComplianceService --> KYC
    ComplianceService --> PostgreSQL
    
    UserService --> PostgreSQL
    UserService --> Redis
    
    NotificationService --> MessageQueue
    
    AnalyticsService --> PostgreSQL
    AnalyticsService --> Indexers
```

### Multi-Chain Payment Architecture

```mermaid
sequenceDiagram
    participant User
    participant Frontend
    participant PaymentService
    participant Oracle
    participant BTCChain as Bitcoin Network
    participant ETHChain as Ethereum Network
    participant SOLChain as Solana Network
    participant OwnershipContract
    
    User->>Frontend: Initiate Purchase
    Frontend->>PaymentService: Request Payment Address
    PaymentService->>Oracle: Get Current Prices
    Oracle-->>PaymentService: BTC/ETH/SOL Prices
    PaymentService-->>Frontend: Payment Address + Amount
    Frontend-->>User: Display Payment Info
    
    User->>BTCChain: Send Payment
    BTCChain->>PaymentService: Transaction Detected
    PaymentService->>BTCChain: Wait for 6 Confirmations
    BTCChain-->>PaymentService: Finality Reached
    
    PaymentService->>Oracle: Verify Price at Payment Time
    Oracle-->>PaymentService: Price Confirmed
    PaymentService->>OwnershipContract: Transfer Tokens
    OwnershipContract-->>User: Tokens Received
    PaymentService->>Frontend: Purchase Complete
```


## Components and Interfaces

### 1. Asset Service

**Responsibilities:**
- Asset listing creation and validation
- Asset metadata management
- Document storage and retrieval
- Verification workflow coordination
- SPV creation coordination

**Key Interfaces:**

```typescript
interface AssetService {
  createListing(assetData: AssetListingRequest): Promise<AssetListing>;
  updateAsset(assetId: string, updates: AssetUpdate): Promise<AssetListing>;
  getAsset(assetId: string): Promise<AssetListing>;
  searchAssets(filters: AssetFilters): Promise<AssetListing[]>;
  initiateVerification(assetId: string): Promise<VerificationRequest>;
  uploadDocument(assetId: string, document: File): Promise<DocumentReference>;
}

interface AssetListingRequest {
  assetType: AssetType;
  title: string;
  description: string;
  valuation: number;
  location: Location;
  fractionCount: number;
  documents: DocumentReference[];
  legalStructure: SPVConfiguration;
}

interface AssetListing {
  id: string;
  assetType: AssetType;
  title: string;
  description: string;
  valuation: number;
  location: Location;
  fractionCount: number;
  availableFractions: number;
  ownershipContractAddress: string;
  spvDetails: SPVDetails;
  verificationStatus: VerificationStatus;
  documents: DocumentReference[];
  createdAt: Date;
  updatedAt: Date;
}

enum AssetType {
  REAL_ESTATE = "REAL_ESTATE",
  VEHICLE = "VEHICLE",
  MACHINERY = "MACHINERY",
  ART = "ART",
  BUSINESS = "BUSINESS",
  DIGITAL = "DIGITAL"
}

enum VerificationStatus {
  PENDING = "PENDING",
  IN_PROGRESS = "IN_PROGRESS",
  VERIFIED = "VERIFIED",
  REJECTED = "REJECTED"
}
```

### 2. Payment Service

**Responsibilities:**
- Multi-chain payment address generation
- Payment monitoring and confirmation
- Finality verification
- Price oracle integration
- Payment-to-token transfer coordination
- Refund processing

**Key Interfaces:**

```typescript
interface PaymentService {
  generatePaymentAddress(
    purchaseRequest: PurchaseRequest
  ): Promise<PaymentAddress>;
  
  monitorPayment(paymentId: string): Promise<PaymentStatus>;
  
  verifyPayment(
    paymentId: string,
    txHash: string
  ): Promise<PaymentVerification>;
  
  processRefund(paymentId: string, reason: string): Promise<RefundStatus>;
  
  getCurrentPrices(): Promise<CryptoPrices>;
}

interface PurchaseRequest {
  assetId: string;
  fractionCount: number;
  paymentChain: PaymentChain;
  buyerAddress: string;
}

interface PaymentAddress {
  paymentId: string;
  address: string;
  chain: PaymentChain;
  amountRequired: ChainAmount;
  expiresAt: Date;
  priceSnapshot: CryptoPrices;
}

interface ChainAmount {
  chain: PaymentChain;
  amount: string;
  decimals: number;
}

enum PaymentChain {
  BITCOIN = "BITCOIN",
  ETHEREUM = "ETHEREUM",
  SOLANA = "SOLANA"
}

interface PaymentVerification {
  verified: boolean;
  txHash: string;
  confirmations: number;
  finalityReached: boolean;
  amountPaid: ChainAmount;
  amountRequired: ChainAmount;
  priceAtPayment: number;
}

interface CryptoPrices {
  btcUsd: number;
  ethUsd: number;
  solUsd: number;
  timestamp: Date;
  sources: OracleSource[];
}
```

### 3. Governance Service

**Responsibilities:**
- Proposal creation and management
- Vote recording and tallying
- Quorum verification
- Proposal execution coordination
- Voting power calculation

**Key Interfaces:**

```typescript
interface GovernanceService {
  createProposal(proposal: ProposalRequest): Promise<Proposal>;
  
  vote(proposalId: string, vote: Vote): Promise<VoteReceipt>;
  
  getProposal(proposalId: string): Promise<Proposal>;
  
  tallyVotes(proposalId: string): Promise<VoteTally>;
  
  executeProposal(proposalId: string): Promise<ExecutionResult>;
  
  getVotingPower(assetId: string, address: string): Promise<VotingPower>;
}

interface ProposalRequest {
  assetId: string;
  proposalType: ProposalType;
  title: string;
  description: string;
  executionData?: string;
  votingPeriodDays: number;
}

interface Proposal {
  id: string;
  assetId: string;
  proposalType: ProposalType;
  title: string;
  description: string;
  proposer: string;
  votingStartTime: Date;
  votingEndTime: Date;
  status: ProposalStatus;
  voteTally: VoteTally;
  executionData?: string;
}

enum ProposalType {
  MAINTENANCE = "MAINTENANCE",
  USAGE_SCHEDULING = "USAGE_SCHEDULING",
  ASSET_SALE = "ASSET_SALE",
  FEE_ADJUSTMENT = "FEE_ADJUSTMENT",
  GOVERNANCE_CHANGE = "GOVERNANCE_CHANGE"
}

enum ProposalStatus {
  ACTIVE = "ACTIVE",
  PASSED = "PASSED",
  REJECTED = "REJECTED",
  EXECUTED = "EXECUTED",
  CANCELLED = "CANCELLED"
}

interface Vote {
  proposalId: string;
  voter: string;
  support: boolean;
  votingPower: number;
  signature: string;
}

interface VoteTally {
  totalVotingPower: number;
  votesFor: number;
  votesAgainst: number;
  quorumRequired: number;
  quorumReached: boolean;
  passed: boolean;
}
```


### 4. Compliance Service

**Responsibilities:**
- KYC/AML verification coordination
- Jurisdiction determination
- Regulatory rule enforcement
- Compliance reporting
- Sanctions screening

**Key Interfaces:**

```typescript
interface ComplianceService {
  initiateKYC(userId: string, kycData: KYCData): Promise<KYCVerification>;
  
  checkAML(userId: string): Promise<AMLResult>;
  
  determineJurisdiction(userId: string): Promise<Jurisdiction>;
  
  checkTransferEligibility(
    userId: string,
    assetId: string,
    amount: number
  ): Promise<EligibilityResult>;
  
  generateComplianceReport(
    reportType: ReportType,
    period: DateRange
  ): Promise<ComplianceReport>;
}

interface KYCData {
  fullName: string;
  dateOfBirth: Date;
  nationality: string;
  address: Address;
  idDocument: DocumentReference;
  selfieDocument: DocumentReference;
}

interface KYCVerification {
  userId: string;
  status: KYCStatus;
  verifiedAt?: Date;
  expiresAt?: Date;
  rejectionReason?: string;
}

enum KYCStatus {
  PENDING = "PENDING",
  APPROVED = "APPROVED",
  REJECTED = "REJECTED",
  EXPIRED = "EXPIRED"
}

interface AMLResult {
  userId: string;
  riskLevel: RiskLevel;
  flags: AMLFlag[];
  screenedAt: Date;
}

enum RiskLevel {
  LOW = "LOW",
  MEDIUM = "MEDIUM",
  HIGH = "HIGH",
  PROHIBITED = "PROHIBITED"
}

interface Jurisdiction {
  country: string;
  state?: string;
  rules: ComplianceRule[];
}

interface ComplianceRule {
  ruleType: RuleType;
  description: string;
  parameters: Record<string, any>;
}

enum RuleType {
  INVESTMENT_LIMIT = "INVESTMENT_LIMIT",
  ACCREDITED_INVESTOR_REQUIRED = "ACCREDITED_INVESTOR_REQUIRED",
  ASSET_TYPE_RESTRICTION = "ASSET_TYPE_RESTRICTION",
  HOLDING_PERIOD = "HOLDING_PERIOD"
}

interface EligibilityResult {
  eligible: boolean;
  reasons: string[];
  requiredActions: string[];
}
```

### 5. User Service

**Responsibilities:**
- User registration and authentication
- Profile management
- Wallet address management
- Session management
- Notification preferences

**Key Interfaces:**

```typescript
interface UserService {
  registerUser(registration: UserRegistration): Promise<User>;
  
  authenticateUser(credentials: Credentials): Promise<AuthToken>;
  
  getUser(userId: string): Promise<User>;
  
  updateProfile(userId: string, updates: ProfileUpdate): Promise<User>;
  
  addWalletAddress(
    userId: string,
    address: string,
    signature: string
  ): Promise<WalletAddress>;
  
  getUserPortfolio(userId: string): Promise<Portfolio>;
}

interface UserRegistration {
  email: string;
  walletAddress: string;
  walletSignature: string;
}

interface User {
  id: string;
  email: string;
  walletAddresses: WalletAddress[];
  kycStatus: KYCStatus;
  jurisdiction: Jurisdiction;
  createdAt: Date;
  lastLoginAt: Date;
}

interface WalletAddress {
  address: string;
  chain: string;
  verified: boolean;
  addedAt: Date;
}

interface Portfolio {
  userId: string;
  totalValueUsd: number;
  assets: PortfolioAsset[];
  totalRevenue: number;
  totalFeesPaid: number;
}

interface PortfolioAsset {
  assetId: string;
  assetTitle: string;
  fractionCount: number;
  ownershipPercentage: number;
  currentValueUsd: number;
  purchasePriceUsd: number;
  revenueReceived: number;
  feesPaid: number;
}
```


### 6. Smart Contract Architecture

**Ownership Token Contract (ERC-1155 Hybrid)**

```solidity
// Hybrid token combining fungible and non-fungible characteristics
interface IOwnershipToken {
    // Asset-level functions
    function initialize(
        address assetOwner,
        uint256 totalFractions,
        string memory assetURI
    ) external;
    
    // Transfer functions with compliance checks
    function transfer(
        address to,
        uint256 amount
    ) external returns (bool);
    
    function transferFrom(
        address from,
        address to,
        uint256 amount
    ) external returns (bool);
    
    // Governance functions
    function getVotingPower(address owner) external view returns (uint256);
    
    function snapshot() external returns (uint256);
    
    // Revenue distribution
    function distributeRevenue(uint256 amount) external;
    
    function claimRevenue() external returns (uint256);
    
    // Compliance hooks
    function setTransferRestriction(
        RestrictionType restrictionType,
        bytes memory restrictionData
    ) external;
    
    function checkTransferEligibility(
        address from,
        address to,
        uint256 amount
    ) external view returns (bool);
    
    // Emergency controls
    function pause() external;
    
    function unpause() external;
}

enum RestrictionType {
    NONE,
    HOLDING_PERIOD,
    ACCREDITED_ONLY,
    JURISDICTION_WHITELIST
}
```

**Escrow Contract for Secondary Market**

```solidity
interface IEscrowContract {
    // Create sell order
    function createSellOrder(
        address tokenContract,
        uint256 amount,
        uint256 pricePerToken,
        address paymentToken
    ) external returns (uint256 orderId);
    
    // Cancel sell order
    function cancelSellOrder(uint256 orderId) external;
    
    // Fill buy order
    function fillBuyOrder(
        uint256 orderId,
        uint256 amount
    ) external payable;
    
    // Claim proceeds
    function claimProceeds(uint256 orderId) external;
    
    // Emergency withdrawal
    function emergencyWithdraw(uint256 orderId) external;
}
```

**Governance Contract**

```solidity
interface IGovernanceContract {
    // Proposal creation
    function createProposal(
        address tokenContract,
        ProposalType proposalType,
        string memory description,
        bytes memory executionData,
        uint256 votingPeriod
    ) external returns (uint256 proposalId);
    
    // Voting
    function castVote(
        uint256 proposalId,
        bool support
    ) external;
    
    // Execution
    function executeProposal(uint256 proposalId) external;
    
    // Query functions
    function getProposalState(
        uint256 proposalId
    ) external view returns (ProposalState);
    
    function getVotes(
        uint256 proposalId,
        address voter
    ) external view returns (uint256);
}

enum ProposalState {
    Pending,
    Active,
    Canceled,
    Defeated,
    Succeeded,
    Queued,
    Expired,
    Executed
}
```

**Multi-Signature Wallet Contract**

```solidity
interface IMultiSigWallet {
    // Submit transaction
    function submitTransaction(
        address destination,
        uint256 value,
        bytes memory data
    ) external returns (uint256 txId);
    
    // Confirm transaction
    function confirmTransaction(uint256 txId) external;
    
    // Revoke confirmation
    function revokeConfirmation(uint256 txId) external;
    
    // Execute transaction
    function executeTransaction(uint256 txId) external;
    
    // Owner management
    function addOwner(address owner) external;
    
    function removeOwner(address owner) external;
    
    function changeRequirement(uint256 required) external;
}
```


## Data Models

### Database Schema

**Users Table**
```sql
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email VARCHAR(255) UNIQUE NOT NULL,
    kyc_status VARCHAR(50) NOT NULL,
    jurisdiction_country VARCHAR(2),
    jurisdiction_state VARCHAR(50),
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    last_login_at TIMESTAMP
);

CREATE INDEX idx_users_email ON users(email);
CREATE INDEX idx_users_kyc_status ON users(kyc_status);
```

**Wallet Addresses Table**
```sql
CREATE TABLE wallet_addresses (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    address VARCHAR(255) NOT NULL,
    chain VARCHAR(50) NOT NULL,
    verified BOOLEAN NOT NULL DEFAULT false,
    added_at TIMESTAMP NOT NULL DEFAULT NOW(),
    UNIQUE(address, chain)
);

CREATE INDEX idx_wallet_addresses_user_id ON wallet_addresses(user_id);
CREATE INDEX idx_wallet_addresses_address ON wallet_addresses(address);
```

**Assets Table**
```sql
CREATE TABLE assets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_type VARCHAR(50) NOT NULL,
    title VARCHAR(500) NOT NULL,
    description TEXT,
    valuation DECIMAL(20, 2) NOT NULL,
    location_country VARCHAR(2),
    location_state VARCHAR(50),
    location_city VARCHAR(255),
    fraction_count INTEGER NOT NULL,
    available_fractions INTEGER NOT NULL,
    ownership_contract_address VARCHAR(255),
    ownership_chain VARCHAR(50),
    spv_entity_id VARCHAR(255),
    verification_status VARCHAR(50) NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_assets_type ON assets(asset_type);
CREATE INDEX idx_assets_verification_status ON assets(verification_status);
CREATE INDEX idx_assets_contract_address ON assets(ownership_contract_address);
```

**Ownership Records Table**
```sql
CREATE TABLE ownership_records (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id),
    owner_address VARCHAR(255) NOT NULL,
    fraction_count INTEGER NOT NULL,
    ownership_percentage DECIMAL(10, 6) NOT NULL,
    acquired_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_ownership_asset_id ON ownership_records(asset_id);
CREATE INDEX idx_ownership_owner_address ON ownership_records(owner_address);
CREATE UNIQUE INDEX idx_ownership_asset_owner ON ownership_records(asset_id, owner_address);
```

**Payments Table**
```sql
CREATE TABLE payments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    payment_id VARCHAR(255) UNIQUE NOT NULL,
    user_id UUID NOT NULL REFERENCES users(id),
    asset_id UUID NOT NULL REFERENCES assets(id),
    payment_chain VARCHAR(50) NOT NULL,
    payment_address VARCHAR(255) NOT NULL,
    amount_required DECIMAL(30, 18) NOT NULL,
    amount_paid DECIMAL(30, 18),
    usd_value DECIMAL(20, 2) NOT NULL,
    tx_hash VARCHAR(255),
    confirmations INTEGER DEFAULT 0,
    finality_reached BOOLEAN DEFAULT false,
    status VARCHAR(50) NOT NULL,
    price_snapshot JSONB NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMP NOT NULL
);

CREATE INDEX idx_payments_user_id ON payments(user_id);
CREATE INDEX idx_payments_asset_id ON payments(asset_id);
CREATE INDEX idx_payments_status ON payments(status);
CREATE INDEX idx_payments_tx_hash ON payments(tx_hash);
```

**Proposals Table**
```sql
CREATE TABLE proposals (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id),
    proposal_type VARCHAR(50) NOT NULL,
    title VARCHAR(500) NOT NULL,
    description TEXT,
    proposer_address VARCHAR(255) NOT NULL,
    voting_start_time TIMESTAMP NOT NULL,
    voting_end_time TIMESTAMP NOT NULL,
    status VARCHAR(50) NOT NULL,
    votes_for DECIMAL(20, 6) DEFAULT 0,
    votes_against DECIMAL(20, 6) DEFAULT 0,
    total_voting_power DECIMAL(20, 6) NOT NULL,
    quorum_required DECIMAL(10, 6) NOT NULL,
    execution_data TEXT,
    executed_at TIMESTAMP,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_proposals_asset_id ON proposals(asset_id);
CREATE INDEX idx_proposals_status ON proposals(status);
CREATE INDEX idx_proposals_voting_end_time ON proposals(voting_end_time);
```

**Votes Table**
```sql
CREATE TABLE votes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    proposal_id UUID NOT NULL REFERENCES proposals(id),
    voter_address VARCHAR(255) NOT NULL,
    support BOOLEAN NOT NULL,
    voting_power DECIMAL(20, 6) NOT NULL,
    tx_hash VARCHAR(255),
    voted_at TIMESTAMP NOT NULL DEFAULT NOW(),
    UNIQUE(proposal_id, voter_address)
);

CREATE INDEX idx_votes_proposal_id ON votes(proposal_id);
CREATE INDEX idx_votes_voter_address ON votes(voter_address);
```

**Revenue Distributions Table**
```sql
CREATE TABLE revenue_distributions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    asset_id UUID NOT NULL REFERENCES assets(id),
    distribution_period VARCHAR(50) NOT NULL,
    total_revenue DECIMAL(20, 2) NOT NULL,
    total_fees DECIMAL(20, 2) NOT NULL,
    distributable_amount DECIMAL(20, 2) NOT NULL,
    distribution_token VARCHAR(50) NOT NULL,
    status VARCHAR(50) NOT NULL,
    distributed_at TIMESTAMP,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_revenue_distributions_asset_id ON revenue_distributions(asset_id);
CREATE INDEX idx_revenue_distributions_status ON revenue_distributions(status);
```

**Compliance Records Table**
```sql
CREATE TABLE compliance_records (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    record_type VARCHAR(50) NOT NULL,
    data JSONB NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMP
);

CREATE INDEX idx_compliance_user_id ON compliance_records(user_id);
CREATE INDEX idx_compliance_type ON compliance_records(record_type);
CREATE INDEX idx_compliance_expires_at ON compliance_records(expires_at);
```


## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Asset Listing Properties

**Property 1: Fraction Structure Completeness**
*For any* asset listing with specified ownership fractions, the sum of all fractions SHALL equal exactly 100% of total ownership.
**Validates: Requirements 1.3**

**Property 2: Required Field Validation**
*For any* asset submission, if any required field (asset type, description, valuation, location, legal documentation) is missing, the validation SHALL reject the submission.
**Validates: Requirements 1.1**

**Property 3: Document Format Validation**
*For any* uploaded document, if the file format is not in the allowed list (PDF, DOCX, JPG, PNG), the upload SHALL be rejected.
**Validates: Requirements 1.2**

**Property 4: Jurisdiction-Based Documentation Requirements**
*For any* asset with valuation exceeding jurisdiction-specific threshold, the platform SHALL require additional regulatory documentation before approval.
**Validates: Requirements 1.8**

**Property 5: Listing Fee Calculation**
*For any* approved asset listing, the calculated listing fee SHALL be proportional to asset valuation according to the fee schedule, and payment SHALL be required before publication.
**Validates: Requirements 1.6, 1.7**

### Token Creation and Management Properties

**Property 6: Token Minting Accuracy**
*For any* deployed ownership contract, the total minted tokens SHALL equal the specified fraction count, and all initial tokens SHALL be assigned to the asset owner's wallet address.
**Validates: Requirements 2.2, 2.4**

**Property 7: Contract Interface Compliance**
*For any* deployed ownership contract, it SHALL implement both ERC-20 (fungible) and ERC-721 (non-fungible) interface methods as specified in the hybrid standard.
**Validates: Requirements 2.3**

**Property 8: Transfer Restriction Enforcement**
*For any* token transfer attempt, if the transfer violates jurisdiction-specific restrictions (holding period, accredited investor requirement, jurisdiction whitelist), the transfer SHALL be reverted.
**Validates: Requirements 2.5**

**Property 9: Administrative Function Access Control**
*For any* administrative function call on the ownership contract, the call SHALL succeed only if it has the required number of multisig approvals.
**Validates: Requirements 2.6**

**Property 10: Event Emission Completeness**
*For any* token minting, transfer, or burn operation, the contract SHALL emit corresponding blockchain events with complete data (from, to, amount, timestamp).
**Validates: Requirements 2.7**

**Property 11: Upgrade Authorization**
*For any* contract upgrade attempt, the upgrade SHALL succeed only if it has been approved through the governance mechanism and has multisig authorization.
**Validates: Requirements 2.8**

### Multi-Chain Payment Properties

**Property 12: Price Conversion Accuracy**
*For any* purchase request, the displayed equivalent amounts in BTC, ETH, and SOL SHALL be calculated using current oracle prices with maximum 1% deviation from median oracle price.
**Validates: Requirements 3.1**

**Property 13: Payment Address Uniqueness**
*For any* two concurrent purchase requests, the generated payment addresses SHALL be unique (no address reuse).
**Validates: Requirements 3.2**

**Property 14: Finality Confirmation**
*For any* detected payment transaction, the platform SHALL wait for chain-specific finality (6 blocks for BTC, 32 blocks for ETH, 32 slots for SOL) before proceeding with token transfer.
**Validates: Requirements 3.4**

**Property 15: Payment Verification and Token Transfer**
*For any* payment that reaches finality with sufficient amount (verified against oracle price at payment initiation time), the platform SHALL transfer the corresponding ownership tokens to the buyer's wallet and record the transaction in the compliance database.
**Validates: Requirements 3.5, 3.7, 3.8**

**Property 16: Insufficient Payment Refund**
*For any* payment that reaches finality with insufficient amount (less than required after oracle price verification), the platform SHALL refund the payment minus network fees to the sender.
**Validates: Requirements 3.6**

**Property 17: Double-Spend Prevention**
*For any* ownership fractions being purchased, while payment is in progress (detected but not finalized), those fractions SHALL be locked and unavailable for other purchase attempts.
**Validates: Requirements 3.9**

### KYC/AML Compliance Properties

**Property 18: Registration Requirements**
*For any* user registration attempt, if email or wallet address is missing, the registration SHALL be rejected.
**Validates: Requirements 4.1**

**Property 19: Purchase Authorization**
*For any* asset purchase attempt by a user, if the user's KYC status is not "APPROVED", the purchase SHALL be blocked.
**Validates: Requirements 4.2**

**Property 20: High-Risk User Blocking**
*For any* user whose AML screening returns "HIGH" or "PROHIBITED" risk level, the platform SHALL block the user from all purchase and trading activities.
**Validates: Requirements 4.5**

**Property 21: Compliance Record Retention**
*For any* KYC/AML record, the record SHALL be retained in the system for minimum 7 years from creation date and SHALL NOT be deleted before this period.
**Validates: Requirements 4.6**

**Property 22: Accredited Investor Verification**
*For any* asset purchase in a jurisdiction requiring accredited investor status, if the user has not provided verified accreditation documentation, the purchase SHALL be blocked.
**Validates: Requirements 4.7**

**Property 23: Wallet Ownership Verification**
*For any* wallet address change request, if the signature verification fails (signature does not match the new wallet address), the change SHALL be rejected.
**Validates: Requirements 4.8**

### Secondary Market Properties

**Property 24: Sell Order Creation and Escrow**
*For any* sell order creation, the specified ownership tokens SHALL be transferred to the escrow contract and locked until the order is filled or cancelled.
**Validates: Requirements 5.1, 5.2**

**Property 25: Buyer Eligibility Verification**
*For any* secondary market purchase attempt, if the buyer has not completed KYC/AML verification, the purchase SHALL be blocked.
**Validates: Requirements 5.3**

**Property 26: Escrow Release and Payment Distribution**
*For any* completed secondary market trade, the ownership tokens SHALL be transferred from escrow to buyer, and payment SHALL be released to seller with transaction fee deducted.
**Validates: Requirements 5.5, 5.6**

**Property 27: Transfer Restriction Enforcement in Secondary Market**
*For any* secondary market trade, if the transfer violates smart contract restrictions (holding period, accredited investor requirement), the trade SHALL be blocked.
**Validates: Requirements 5.7**

**Property 28: DAO Membership Update**
*For any* completed ownership transfer (primary or secondary market), the Asset DAO membership records SHALL be updated to reflect the new ownership distribution.
**Validates: Requirements 5.8**

### Governance Properties

**Property 29: Proposal Format Validation**
*For any* governance proposal submission, if required fields (title, description, proposal type, voting period) are missing or invalid, the submission SHALL be rejected.
**Validates: Requirements 6.1**

**Property 30: Proposal Notification**
*For any* submitted governance proposal, all current co-owners of that asset SHALL receive notification within 1 hour of submission.
**Validates: Requirements 6.2**

**Property 31: Voting Power Calculation**
*For any* governance proposal, each co-owner's voting power SHALL be calculated as their ownership token balance at the proposal snapshot time divided by total token supply, and SHALL remain fixed throughout the voting period.
**Validates: Requirements 6.3, 6.9**

**Property 32: Vote Recording**
*For any* cast vote, the vote SHALL be recorded on-chain with voter address, support (for/against), voting power, and timestamp, and SHALL be immutable after recording.
**Validates: Requirements 6.4**

**Property 33: Quorum and Approval Determination**
*For any* governance proposal when voting period ends, if total voting power cast is >= quorum requirement AND votes for > votes against, the proposal SHALL be marked as approved; otherwise SHALL be marked as rejected.
**Validates: Requirements 6.5, 6.6**

**Property 34: Proposal Execution Authorization**
*For any* approved proposal requiring on-chain execution, the execution SHALL use the multisig wallet and SHALL succeed only with required number of signatures.
**Validates: Requirements 6.8**

### Usage Rights Properties

**Property 35: Usage Eligibility Verification**
*For any* usage time request, if the co-owner's ownership percentage is below the minimum threshold for that asset, the request SHALL be rejected.
**Validates: Requirements 7.2**

**Property 36: Scheduling Conflict Detection**
*For any* usage booking request, if the requested time slot overlaps with an existing confirmed booking, the request SHALL be rejected.
**Validates: Requirements 7.3**

**Property 37: Usage Day Allocation**
*For any* co-owner of a physical asset, the allocated annual usage days SHALL be proportional to their ownership percentage (ownership% × total available days per year).
**Validates: Requirements 7.6**

**Property 38: Cancellation and Slot Release**
*For any* usage booking cancellation within the cancellation window, the time slot SHALL be released and become available for other co-owners to book.
**Validates: Requirements 7.8**

### Revenue Distribution Properties

**Property 39: Revenue Share Calculation**
*For any* revenue distribution event, each co-owner's share SHALL be calculated as (total revenue - maintenance fees - platform fees) × ownership percentage, and SHALL be transferred to their wallet.
**Validates: Requirements 8.2, 8.3, 8.4**

**Property 40: Distribution Token Support**
*For any* revenue distribution, the platform SHALL support distribution in USDC, USDT, or the asset's native revenue token as specified in the asset configuration.
**Validates: Requirements 8.5**

**Property 41: Revenue Accounting Transparency**
*For any* asset, all revenue receipts, fee deductions, and distributions SHALL be recorded in an immutable ledger accessible to all co-owners.
**Validates: Requirements 8.1, 8.7**

**Property 42: Insufficient Revenue Notification**
*For any* distribution period where revenue is insufficient to cover maintenance fees, all co-owners SHALL be notified and fee collection SHALL be initiated.
**Validates: Requirements 8.8**

### Maintenance Fee Properties

**Property 43: Maintenance Fee Calculation**
*For any* maintenance fee collection event, each co-owner's share SHALL be calculated as total maintenance cost × ownership percentage.
**Validates: Requirements 9.1**

**Property 44: Multi-Chain Fee Payment**
*For any* maintenance fee payment, the platform SHALL accept payment in any supported cryptocurrency (BTC, ETH, SOL, USDC, USDT) with amount calculated using current oracle prices.
**Validates: Requirements 9.3**

**Property 45: Late Fee Assessment**
*For any* maintenance fee payment that is received after the deadline, the platform SHALL assess late fees according to the Asset DAO rules and add them to the co-owner's balance due.
**Validates: Requirements 9.4**

**Property 46: Forced Sale Trigger**
*For any* co-owner who fails to pay maintenance fees after the grace period expires, the platform SHALL initiate forced sale of their ownership fractions to recover the outstanding fees.
**Validates: Requirements 9.5**

### Oracle Integration Properties

**Property 47: Multi-Oracle Price Aggregation**
*For any* price query, the platform SHALL query at least 3 different oracle providers and calculate the median price to prevent manipulation.
**Validates: Requirements 10.2, 10.3**

**Property 48: Oracle Price Divergence Detection**
*For any* price query, if the maximum price divergence among oracle responses exceeds 5%, the platform SHALL flag the query for manual review and pause automated processing.
**Validates: Requirements 10.4**

**Property 49: Price Cache Expiration**
*For any* cached oracle price, the cache SHALL expire after 60 seconds, and subsequent queries SHALL fetch fresh prices from oracles.
**Validates: Requirements 10.5**

**Property 50: Payment Price Snapshot**
*For any* payment verification, the platform SHALL use the oracle price snapshot from the payment initiation time (not current time) to determine if payment amount is sufficient.
**Validates: Requirements 10.6**

**Property 51: Oracle Failure Handling**
*For any* price query, if all configured oracle providers fail to respond or return errors, the platform SHALL pause payment processing and alert administrators.
**Validates: Requirements 10.8**

### Cross-Chain Bridge Properties

**Property 52: Bridge Chain Validation**
*For any* cross-chain token transfer request, if the destination chain is not in the supported chains list, the request SHALL be rejected.
**Validates: Requirements 11.1**

**Property 53: Cross-Chain Token Peg Invariant**
*For any* cross-chain bridge operation (lock on source chain, mint on destination chain), the total token supply across all chains SHALL remain constant (1:1 peg maintained).
**Validates: Requirements 11.2, 11.3, 11.4**

**Property 54: Bridge Failure Rollback**
*For any* bridge transfer that fails after locking tokens on source chain, the tokens SHALL be unlocked on source chain and bridge fees SHALL be refunded to the user.
**Validates: Requirements 11.7**

### Smart Contract Security Properties

**Property 55: Proxy Pattern Implementation**
*For any* deployed ownership contract, it SHALL use the proxy pattern (implementation contract + proxy contract) to enable upgradeability without changing the contract address.
**Validates: Requirements 12.1**

**Property 56: Upgrade Timelock Enforcement**
*For any* proposed contract upgrade, the upgrade SHALL NOT be executable until 48 hours have passed since the upgrade proposal was submitted and approved.
**Validates: Requirements 12.3**

**Property 57: Circuit Breaker Functionality**
*For any* ownership contract, when the circuit breaker is triggered, all state-changing functions (transfer, mint, burn) SHALL be paused until the circuit breaker is reset by authorized administrators.
**Validates: Requirements 12.5**

### Asset Verification and Insurance Properties

**Property 58: Verification Report Requirement**
*For any* asset listing, if a third-party verification report is not uploaded and validated, the asset SHALL NOT be approved for listing.
**Validates: Requirements 13.1**

**Property 59: Physical Asset Inspection Requirement**
*For any* asset with type REAL_ESTATE, VEHICLE, MACHINERY, or ART, an on-site inspection report with photos SHALL be required before listing approval.
**Validates: Requirements 13.2**

**Property 60: Insurance Coverage Validation**
*For any* asset, if the insurance policy coverage amount is less than the asset valuation, the listing SHALL be rejected or suspended until adequate coverage is obtained.
**Validates: Requirements 13.5**

**Property 61: Insurance Proceeds Distribution**
*For any* insurance claim payout, the proceeds SHALL be distributed to co-owners proportionally to their ownership percentage.
**Validates: Requirements 13.8**

### Dispute Resolution Properties

**Property 62: Dispute Notification**
*For any* submitted dispute, all parties involved in the dispute (identified by the dispute type and asset) SHALL receive notification within 24 hours.
**Validates: Requirements 14.2**

**Property 63: Dispute Escalation**
*For any* dispute in mediation status, if mediation fails (no resolution after 30 days or mediator declares impasse), the dispute SHALL automatically escalate to arbitration tier.
**Validates: Requirements 14.5**

**Property 64: Arbitration Decision Enforcement**
*For any* arbitration decision, the platform SHALL execute the decision through smart contract calls (token transfers, access revocations, etc.) within 48 hours of decision rendering.
**Validates: Requirements 14.6**

### Regulatory Compliance Properties

**Property 65: Jurisdiction Rule Application**
*For any* user action (registration, purchase, transfer), the platform SHALL apply the compliance rules specific to the user's determined jurisdiction.
**Validates: Requirements 15.2**

**Property 66: Regulatory Report Generation**
*For any* transaction that meets regulatory reporting thresholds (SAR threshold, CTR threshold), the platform SHALL automatically generate and queue the required report for filing.
**Validates: Requirements 15.5**

**Property 67: Sanctions Screening**
*For any* user registration or transaction, if the user's IP address, KYC data, or wallet address matches OFAC sanctions list, the action SHALL be blocked and flagged for compliance review.
**Validates: Requirements 15.7**

**Property 68: Audit Trail Retention**
*For any* compliance decision (KYC approval, transaction block, report filing), the decision and supporting data SHALL be recorded in an immutable audit trail and retained for 10 years.
**Validates: Requirements 15.8**

### Analytics and Reporting Properties

**Property 69: Portfolio Valuation Accuracy**
*For any* user portfolio view, the total portfolio value SHALL be calculated as the sum of (ownership percentage × current asset valuation) across all owned assets, using current oracle prices.
**Validates: Requirements 16.1, 16.2**

**Property 70: ROI Calculation**
*For any* asset in a user's portfolio, the ROI SHALL be calculated as ((current value + revenue received - fees paid) - purchase price) / purchase price × 100%.
**Validates: Requirements 16.4**

**Property 71: Income Tracking Update**
*For any* revenue distribution to a user, the user's income tracking SHALL be automatically updated to reflect the distribution amount and timestamp.
**Validates: Requirements 16.5**

**Property 72: CSV Export Validity**
*For any* transaction history CSV export, the exported file SHALL be valid CSV format with headers and SHALL include all transactions for the specified time period.
**Validates: Requirements 16.7**

### Mobile Application Properties

**Property 73: Push Notification Delivery**
*For any* governance vote, revenue distribution, or usage reminder event, if the user has notifications enabled, a push notification SHALL be sent to their mobile device within 5 minutes of the event.
**Validates: Requirements 17.4**

**Property 74: Minimum Version Enforcement**
*For any* mobile app API request, if the app version is below the minimum required version, the request SHALL be rejected with an upgrade required error.
**Validates: Requirements 17.7**

**Property 75: Certificate Pinning Validation**
*For any* mobile app HTTPS request, if the server certificate does not match the pinned certificate, the connection SHALL be rejected to prevent man-in-the-middle attacks.
**Validates: Requirements 17.8**

### Liquidity Incentive Properties

**Property 76: Market Maker Identification**
*For any* asset with secondary market liquidity below threshold (bid-ask spread > 10% or order book depth < $10,000), the platform SHALL identify and invite market makers.
**Validates: Requirements 18.1**

**Property 77: Market Maker Fee Reduction**
*For any* trade executed by a verified market maker, the transaction fee SHALL be reduced by the configured market maker discount percentage.
**Validates: Requirements 18.2**

**Property 78: Minimum Spread Verification**
*For any* market maker order, if the bid-ask spread is less than the minimum required spread (0.5%), the order SHALL be rejected.
**Validates: Requirements 18.3**

**Property 79: Liquidity Reward Calculation**
*For any* monthly liquidity reward distribution, each market maker's reward SHALL be calculated based on their order book depth contribution and fill rate, weighted by time.
**Validates: Requirements 18.5**

**Property 80: Low Liquidity Notification**
*For any* asset where liquidity metrics fall below threshold, the Asset DAO SHALL receive notification with suggested incentive programs.
**Validates: Requirements 18.8**

### Asset Exit and Liquidation Properties

**Property 81: Liquidation Supermajority Requirement**
*For any* asset liquidation proposal, the proposal SHALL be approved only if votes in favor represent >= 66% of total voting power.
**Validates: Requirements 19.2**

**Property 82: Liquidation Proceeds Distribution**
*For any* completed asset sale, the proceeds SHALL be distributed to co-owners as (sale price - outstanding fees - platform fees) × ownership percentage.
**Validates: Requirements 19.5, 19.6**

**Property 83: Token Burn on Liquidation**
*For any* completed asset liquidation, after all proceeds are distributed, all ownership tokens for that asset SHALL be burned (total supply reduced to zero).
**Validates: Requirements 19.7**

### Platform Governance Properties

**Property 84: Governance Token Reward Proportionality**
*For any* asset purchase, the buyer SHALL receive governance tokens proportional to the USD value of the purchase (1 governance token per $100 spent).
**Validates: Requirements 20.2**

**Property 85: Liquidity Provider Bonus Rewards**
*For any* user providing liquidity in the secondary market, they SHALL receive additional governance tokens based on liquidity provided and duration (bonus multiplier applied).
**Validates: Requirements 20.3**

**Property 86: Platform Proposal Stake Requirement**
*For any* platform-wide governance proposal submission, if the proposer does not hold the minimum required governance token stake (10,000 tokens), the submission SHALL be rejected.
**Validates: Requirements 20.5**

**Property 87: Platform Voting Period Enforcement**
*For any* platform-wide governance proposal, the voting period SHALL be minimum 7 days, and the proposal SHALL NOT be executable before this period ends.
**Validates: Requirements 20.6**

**Property 88: Fee Dividend Distribution**
*For any* quarterly platform fee distribution, governance token holders SHALL receive dividends proportional to their token holdings (token balance / total supply × distributable fees).
**Validates: Requirements 20.8**


## Damage Liability System Architecture

### Overview

The damage liability system provides automated damage reporting, investigation, liability determination, and cost allocation for co-owned assets. It integrates with the booking system, governance, and payment processing to ensure fair and transparent damage resolution.

### Components

#### 1. Damage Reporting Service

**Responsibilities:**
- Damage report creation and validation
- Photo/evidence storage
- Stakeholder notifications
- Status workflow management
- Statistics and reporting

**Key Interfaces:**

```typescript
interface DamageReportingService {
  submitDamageReport(report: CreateDamageReport): Promise<DamageReport>;
  getDamageReport(reportId: string): Promise<DamageReport>;
  getAssetDamageReports(assetId: string): Promise<DamageReport[]>;
  updateDamageReport(reportId: string, updates: UpdateDamageReport): Promise<DamageReport>;
  getAssetDamageStatistics(assetId: string): Promise<DamageStatistics>;
}

interface CreateDamageReport {
  assetId: string;
  reportedBy: string;
  discoveredAt: Date;
  description: string;
  estimatedCost: number;
  photos: string[];
  relatedBookingId?: string;
}

interface DamageReport {
  id: string;
  assetId: string;
  reportedBy: string;
  discoveredAt: Date;
  reportedAt: Date;
  damageType: DamageType;
  severity: DamageSeverity;
  status: DamageStatus;
  description: string;
  estimatedCost: number;
  actualCost?: number;
  photos: string[];
  relatedBookingId?: string;
}

enum DamageType {
  ATTRIBUTABLE = "ATTRIBUTABLE",
  WEAR_AND_TEAR = "WEAR_AND_TEAR",
  FORCE_MAJEURE = "FORCE_MAJEURE",
  UNATTRIBUTABLE = "UNATTRIBUTABLE"
}

enum DamageSeverity {
  MINOR = "MINOR",           // < $500
  MODERATE = "MODERATE",     // $500 - $5,000
  SEVERE = "SEVERE",         // $5,000 - $50,000
  CATASTROPHIC = "CATASTROPHIC" // > $50,000
}

enum DamageStatus {
  REPORTED = "REPORTED",
  INVESTIGATING = "INVESTIGATING",
  ASSESSED = "ASSESSED",
  RESOLVED = "RESOLVED",
  DISPUTED = "DISPUTED"
}
```

#### 2. Liability Scoring Service

**Responsibilities:**
- Automated liability score calculation
- Temporal proximity analysis
- Evidence strength assessment
- Pattern history evaluation
- Liability type recommendation
- Allocation percentage calculation

**Key Interfaces:**

```typescript
interface LiabilityScoringService {
  calculateLiabilityScore(damageReportId: string): Promise<LiabilityScore>;
  analyzeTemporalProximity(damageReport: DamageReport, bookings: Booking[]): Promise<TemporalScore>;
  assessEvidenceStrength(investigation: Investigation): Promise<EvidenceScore>;
  evaluatePatternHistory(userId: string, assetId: string): Promise<PatternScore>;
  recommendLiabilityAllocation(liabilityScore: LiabilityScore): Promise<AllocationRecommendation[]>;
}

interface LiabilityScore {
  damageReportId: string;
  overallScore: number; // 0-100
  temporalProximityScore: number;
  evidenceStrengthScore: number;
  patternHistoryScore: number;
  usageCorrelationScore: number;
  recommendedLiability: LiabilityType;
  confidenceLevel: ConfidenceLevel;
  reasoning: string;
  calculatedAt: Date;
}

enum LiabilityType {
  FULL = "FULL",           // Single user 100%
  SHARED = "SHARED",       // Multiple users split
  COLLECTIVE = "COLLECTIVE" // All co-owners proportionally
}

enum ConfidenceLevel {
  LOW = "LOW",           // 0-40
  MEDIUM = "MEDIUM",     // 41-70
  HIGH = "HIGH",         // 71-90
  VERY_HIGH = "VERY_HIGH" // 91-100
}
```

#### 3. Security Deposit Service

**Responsibilities:**
- Dynamic deposit calculation
- Deposit hold and release
- Automatic application to damage costs
- Multi-chain deposit processing
- Refund management

**Key Interfaces:**

```typescript
interface SecurityDepositService {
  calculateDeposit(booking: Booking, userRiskScore: number): Promise<DepositAmount>;
  createSecurityDeposit(deposit: CreateDeposit): Promise<SecurityDeposit>;
  releaseDeposit(depositId: string): Promise<SecurityDeposit>;
  applyDepositToDamage(depositId: string, damageReportId: string): Promise<SecurityDeposit>;
  getDepositByBooking(bookingId: string): Promise<SecurityDeposit>;
}

interface SecurityDeposit {
  id: string;
  bookingId: string;
  userId: string;
  amount: number;
  currency: string;
  status: DepositStatus;
  heldAt?: Date;
  releasedAt?: Date;
  appliedToDamageId?: string;
  refundTxHash?: string;
}

enum DepositStatus {
  HELD = "HELD",
  RELEASED = "RELEASED",
  APPLIED = "APPLIED",
  REFUNDED = "REFUNDED"
}
```

### Correctness Properties

**Property 89: Damage Report Completeness**
*For any* damage report submission, if required fields (asset ID, description, estimated cost, discovery timestamp) are missing, the submission SHALL be rejected.
**Validates: Requirements 21.1**

**Property 90: Severity Auto-Classification**
*For any* damage report with estimated cost, the severity SHALL be automatically classified as Minor (<$500), Moderate ($500-$5K), Severe ($5K-$50K), or Catastrophic (>$50K).
**Validates: Requirements 21.3**

**Property 91: Liability Score Calculation**
*For any* completed investigation, the liability score SHALL be calculated as: (Temporal × 0.40) + (Evidence × 0.30) + (Pattern × 0.20) + (Usage × 0.10) × 100, resulting in a score between 0-100.
**Validates: Requirements 22.1, 22.2, 22.3, 22.4, 22.5**

**Property 92: Liability Type Recommendation**
*For any* liability score ≥ 70, the system SHALL recommend Full Liability; for scores 40-69, SHALL recommend Shared Liability; for scores < 40, SHALL recommend Collective Liability.
**Validates: Requirements 22.6, 22.7, 22.8**

**Property 93: Security Deposit Application**
*For any* damage with held security deposit, if deposit amount ≥ damage cost, the deposit SHALL be fully applied and excess refunded; if deposit < damage cost, deposit SHALL be applied and payment plan created for balance.
**Validates: Requirements 23.4, 23.5, 23.6**

**Property 94: Deposit Release Timing**
*For any* booking that ends without damage reports, the security deposit SHALL be released within 72 hours of booking end time.
**Validates: Requirements 23.3**


## Error Handling

### Error Categories

**1. User Input Errors (4xx)**
- Invalid asset data (missing fields, invalid formats)
- Insufficient funds for purchase
- Unauthorized access attempts
- Invalid wallet signatures
- Duplicate submissions

**Strategy**: Return descriptive error messages to user, log for analytics, do not retry.

**2. External Service Errors (5xx)**
- KYC/AML provider failures
- Oracle provider failures
- Blockchain RPC failures
- IPFS storage failures
- Email/notification service failures

**Strategy**: Implement exponential backoff retry (max 3 attempts), fallback to alternative providers, queue for manual review if all fail.

**3. Blockchain Errors**
- Transaction reverted (insufficient gas, contract logic failure)
- Network congestion (high gas prices)
- Nonce conflicts
- Chain reorganizations

**Strategy**: Implement gas price estimation with buffer, nonce management with locking, transaction monitoring with resubmission logic, wait for deep confirmations.

**4. Payment Processing Errors**
- Payment timeout (user didn't send payment)
- Insufficient payment amount
- Wrong payment address
- Double-spend attempts
- Finality not reached

**Strategy**: Implement payment expiration (24 hours), automatic refund for insufficient payments, payment locking during processing, deep confirmation requirements.

**5. Compliance Errors**
- KYC rejection
- AML high-risk flag
- Jurisdiction restrictions
- Sanctions list match
- Regulatory threshold exceeded

**Strategy**: Block user action immediately, notify compliance team, maintain audit trail, provide appeal process for false positives.

**6. Smart Contract Errors**
- Reentrancy attacks
- Integer overflow/underflow
- Access control violations
- Circuit breaker triggered
- Upgrade failures

**Strategy**: Use OpenZeppelin security libraries, implement checks-effects-interactions pattern, comprehensive testing including fuzzing, formal verification for critical functions, emergency pause functionality.

### Error Response Format

```typescript
interface ErrorResponse {
  error: {
    code: string;           // Machine-readable error code
    message: string;        // Human-readable error message
    details?: any;          // Additional error context
    retryable: boolean;     // Whether client should retry
    retryAfter?: number;    // Seconds to wait before retry
    supportId: string;      // Unique ID for support tracking
  };
}
```

### Circuit Breaker Implementation

```typescript
class CircuitBreaker {
  private failureCount: number = 0;
  private lastFailureTime: Date | null = null;
  private state: 'CLOSED' | 'OPEN' | 'HALF_OPEN' = 'CLOSED';
  
  async execute<T>(
    operation: () => Promise<T>,
    fallback?: () => Promise<T>
  ): Promise<T> {
    if (this.state === 'OPEN') {
      if (this.shouldAttemptReset()) {
        this.state = 'HALF_OPEN';
      } else {
        if (fallback) return fallback();
        throw new Error('Circuit breaker is OPEN');
      }
    }
    
    try {
      const result = await operation();
      this.onSuccess();
      return result;
    } catch (error) {
      this.onFailure();
      if (fallback) return fallback();
      throw error;
    }
  }
  
  private onSuccess(): void {
    this.failureCount = 0;
    this.state = 'CLOSED';
  }
  
  private onFailure(): void {
    this.failureCount++;
    this.lastFailureTime = new Date();
    
    if (this.failureCount >= 5) {
      this.state = 'OPEN';
    }
  }
  
  private shouldAttemptReset(): boolean {
    if (!this.lastFailureTime) return false;
    const timeSinceFailure = Date.now() - this.lastFailureTime.getTime();
    return timeSinceFailure > 60000; // 60 seconds
  }
}
```

### Retry Strategy

```typescript
async function retryWithBackoff<T>(
  operation: () => Promise<T>,
  maxRetries: number = 3,
  baseDelay: number = 1000
): Promise<T> {
  for (let attempt = 0; attempt <= maxRetries; attempt++) {
    try {
      return await operation();
    } catch (error) {
      if (attempt === maxRetries) throw error;
      
      const delay = baseDelay * Math.pow(2, attempt);
      const jitter = Math.random() * 1000;
      await sleep(delay + jitter);
    }
  }
  throw new Error('Max retries exceeded');
}
```

### Transaction Monitoring

```typescript
interface TransactionMonitor {
  // Monitor transaction until finality
  monitorTransaction(
    txHash: string,
    chain: PaymentChain,
    requiredConfirmations: number
  ): Promise<TransactionReceipt>;
  
  // Resubmit transaction with higher gas if stuck
  resubmitIfStuck(
    txHash: string,
    maxWaitMinutes: number
  ): Promise<string>;
  
  // Handle chain reorganization
  handleReorg(
    txHash: string,
    newBlockHash: string
  ): Promise<void>;
}
```


## Testing Strategy

### Overview

The platform requires a comprehensive testing approach combining unit tests, integration tests, and property-based tests. Given the financial and legal implications of the system, testing must be thorough and cover both happy paths and edge cases.

### Testing Pyramid

```
                    /\
                   /  \
                  / E2E \
                 /--------\
                /          \
               / Integration \
              /--------------\
             /                \
            /   Property-Based  \
           /--------------------\
          /                      \
         /       Unit Tests       \
        /--------------------------\
```

### 1. Unit Testing

**Scope**: Individual functions, classes, and components in isolation.

**Tools**:
- **Backend**: Jest (Node.js/TypeScript)
- **Smart Contracts**: Hardhat + Chai (Solidity), Anchor (Rust/Solana)
- **Frontend**: Jest + React Testing Library

**Focus Areas**:
- Input validation functions
- Fee calculation logic
- Data transformation functions
- Error handling paths
- Edge cases (empty inputs, boundary values, null handling)

**Example Unit Tests**:
```typescript
describe('AssetService', () => {
  describe('validateAssetListing', () => {
    it('should reject listing with missing title', () => {
      const invalidAsset = { description: 'test', valuation: 100000 };
      expect(() => validateAssetListing(invalidAsset)).toThrow('Title is required');
    });
    
    it('should reject listing with negative valuation', () => {
      const invalidAsset = { title: 'test', valuation: -100 };
      expect(() => validateAssetListing(invalidAsset)).toThrow('Valuation must be positive');
    });
    
    it('should accept valid listing', () => {
      const validAsset = {
        title: 'Luxury Yacht',
        description: 'Beautiful yacht',
        valuation: 1000000,
        assetType: AssetType.VEHICLE,
        fractionCount: 100
      };
      expect(validateAssetListing(validAsset)).toBe(true);
    });
  });
});
```

### 2. Property-Based Testing

**Scope**: Universal properties that should hold for all valid inputs.

**Tools**:
- **Backend**: fast-check (TypeScript)
- **Smart Contracts**: Foundry (Solidity), Proptest (Rust)

**Configuration**:
- Minimum 100 iterations per property test
- Each test tagged with feature name and property number
- Tag format: `Feature: co-ownership-marketplace, Property N: [property description]`

**Focus Areas**:
- Mathematical invariants (fraction sums, token supply)
- State transitions (payment → token transfer)
- Access control (unauthorized actions fail)
- Round-trip properties (serialize → deserialize)
- Idempotency (repeated operations have same effect)

**Example Property Tests**:

```typescript
import fc from 'fast-check';

describe('Property Tests: Asset Fractions', () => {
  // Feature: co-ownership-marketplace, Property 1: Fraction Structure Completeness
  it('sum of all fractions should equal 100%', () => {
    fc.assert(
      fc.property(
        fc.array(fc.integer({ min: 1, max: 100 }), { minLength: 1, maxLength: 100 }),
        (fractions) => {
          const normalized = normalizeFractions(fractions);
          const sum = normalized.reduce((a, b) => a + b, 0);
          expect(Math.abs(sum - 100)).toBeLessThan(0.01); // Allow for rounding
        }
      ),
      { numRuns: 100 }
    );
  });
});

describe('Property Tests: Token Minting', () => {
  // Feature: co-ownership-marketplace, Property 6: Token Minting Accuracy
  it('minted tokens should equal specified fraction count', async () => {
    fc.assert(
      fc.asyncProperty(
        fc.integer({ min: 1, max: 10000 }),
        fc.ethereumAddress(),
        async (fractionCount, ownerAddress) => {
          const contract = await deployOwnershipContract(fractionCount, ownerAddress);
          const totalSupply = await contract.totalSupply();
          const ownerBalance = await contract.balanceOf(ownerAddress);
          
          expect(totalSupply.toNumber()).toBe(fractionCount);
          expect(ownerBalance.toNumber()).toBe(fractionCount);
        }
      ),
      { numRuns: 100 }
    );
  });
});

describe('Property Tests: Payment Verification', () => {
  // Feature: co-ownership-marketplace, Property 15: Payment Verification and Token Transfer
  it('verified payment should result in token transfer', async () => {
    fc.assert(
      fc.asyncProperty(
        fc.record({
          assetId: fc.uuid(),
          fractionCount: fc.integer({ min: 1, max: 100 }),
          paymentChain: fc.constantFrom('BITCOIN', 'ETHEREUM', 'SOLANA'),
          buyerAddress: fc.ethereumAddress()
        }),
        async (purchaseRequest) => {
          const initialBalance = await getTokenBalance(
            purchaseRequest.assetId,
            purchaseRequest.buyerAddress
          );
          
          const payment = await initiatePayment(purchaseRequest);
          await simulatePayment(payment, 'SUFFICIENT');
          await waitForFinality(payment);
          
          const finalBalance = await getTokenBalance(
            purchaseRequest.assetId,
            purchaseRequest.buyerAddress
          );
          
          expect(finalBalance - initialBalance).toBe(purchaseRequest.fractionCount);
        }
      ),
      { numRuns: 100 }
    );
  });
});

describe('Property Tests: Governance Voting', () => {
  // Feature: co-ownership-marketplace, Property 31: Voting Power Calculation
  it('voting power should be proportional to token holdings', async () => {
    fc.assert(
      fc.asyncProperty(
        fc.array(
          fc.record({
            address: fc.ethereumAddress(),
            tokenBalance: fc.integer({ min: 1, max: 1000 })
          }),
          { minLength: 2, maxLength: 20 }
        ),
        async (coOwners) => {
          const totalSupply = coOwners.reduce((sum, co) => sum + co.tokenBalance, 0);
          
          for (const coOwner of coOwners) {
            const votingPower = await calculateVotingPower(
              coOwner.address,
              coOwner.tokenBalance,
              totalSupply
            );
            
            const expectedPower = coOwner.tokenBalance / totalSupply;
            expect(Math.abs(votingPower - expectedPower)).toBeLessThan(0.0001);
          }
        }
      ),
      { numRuns: 100 }
    );
  });
});

describe('Property Tests: Cross-Chain Bridge', () => {
  // Feature: co-ownership-marketplace, Property 53: Cross-Chain Token Peg Invariant
  it('total supply across all chains should remain constant', async () => {
    fc.assert(
      fc.asyncProperty(
        fc.record({
          sourceChain: fc.constantFrom('ETHEREUM', 'POLYGON', 'SOLANA'),
          destChain: fc.constantFrom('ETHEREUM', 'POLYGON', 'SOLANA'),
          amount: fc.integer({ min: 1, max: 1000 })
        }),
        async (bridgeRequest) => {
          fc.pre(bridgeRequest.sourceChain !== bridgeRequest.destChain);
          
          const initialTotalSupply = await getTotalSupplyAcrossChains();
          
          await bridgeTokens(
            bridgeRequest.sourceChain,
            bridgeRequest.destChain,
            bridgeRequest.amount
          );
          
          const finalTotalSupply = await getTotalSupplyAcrossChains();
          
          expect(finalTotalSupply).toBe(initialTotalSupply);
        }
      ),
      { numRuns: 100 }
    );
  });
});
```

### 3. Integration Testing

**Scope**: Multiple components working together, including external service interactions.

**Tools**:
- **Backend**: Jest with test containers (PostgreSQL, Redis)
- **Smart Contracts**: Hardhat mainnet fork
- **End-to-End**: Playwright

**Focus Areas**:
- API endpoint flows (registration → KYC → purchase)
- Payment processing pipeline (payment detection → verification → token transfer)
- Governance workflow (proposal → voting → execution)
- Cross-service communication (backend ↔ blockchain)

**Example Integration Tests**:
```typescript
describe('Integration: Asset Purchase Flow', () => {
  it('should complete full purchase flow from payment to token receipt', async () => {
    // Setup
    const user = await createTestUser();
    await completeKYC(user.id);
    const asset = await createTestAsset();
    
    // Initiate purchase
    const purchaseRequest = {
      assetId: asset.id,
      fractionCount: 10,
      paymentChain: 'ETHEREUM'
    };
    
    const payment = await api.post('/purchases', purchaseRequest, {
      headers: { Authorization: `Bearer ${user.token}` }
    });
    
    // Simulate payment
    await sendTestPayment(payment.data.paymentAddress, payment.data.amountRequired);
    
    // Wait for processing
    await waitForCondition(
      () => getPaymentStatus(payment.data.paymentId),
      (status) => status === 'COMPLETED',
      30000
    );
    
    // Verify token receipt
    const tokenBalance = await getTokenBalance(asset.contractAddress, user.walletAddress);
    expect(tokenBalance).toBe(10);
    
    // Verify database records
    const ownershipRecord = await db.query(
      'SELECT * FROM ownership_records WHERE asset_id = $1 AND owner_address = $2',
      [asset.id, user.walletAddress]
    );
    expect(ownershipRecord.rows[0].fraction_count).toBe(10);
  });
});
```

### 4. Smart Contract Testing

**Specific Strategies**:

**Foundry Fuzzing**:
```solidity
contract OwnershipTokenTest is Test {
    OwnershipToken token;
    
    function setUp() public {
        token = new OwnershipToken();
        token.initialize(address(this), 1000, "ipfs://test");
    }
    
    // Feature: co-ownership-marketplace, Property 8: Transfer Restriction Enforcement
    function testFuzz_TransferRestrictions(
        address from,
        address to,
        uint256 amount
    ) public {
        vm.assume(from != address(0) && to != address(0));
        vm.assume(amount > 0 && amount <= 1000);
        
        // Set holding period restriction
        token.setTransferRestriction(
            RestrictionType.HOLDING_PERIOD,
            abi.encode(30 days)
        );
        
        // Transfer tokens to 'from' address
        token.transfer(from, amount);
        
        // Attempt immediate transfer (should fail)
        vm.prank(from);
        vm.expectRevert("Holding period not met");
        token.transfer(to, amount);
        
        // Fast forward time
        vm.warp(block.timestamp + 31 days);
        
        // Transfer should now succeed
        vm.prank(from);
        token.transfer(to, amount);
        
        assertEq(token.balanceOf(to), amount);
    }
}
```

**Invariant Testing**:
```solidity
contract OwnershipTokenInvariantTest is Test {
    OwnershipToken token;
    TokenHandler handler;
    
    function setUp() public {
        token = new OwnershipToken();
        token.initialize(address(this), 1000, "ipfs://test");
        handler = new TokenHandler(token);
        
        targetContract(address(handler));
    }
    
    // Feature: co-ownership-marketplace, Property 6: Token Minting Accuracy
    function invariant_TotalSupplyConstant() public {
        assertEq(token.totalSupply(), 1000);
    }
    
    // Feature: co-ownership-marketplace, Property 53: Cross-Chain Token Peg Invariant
    function invariant_BalanceSumEqualsTotalSupply() public {
        uint256 sum = 0;
        address[] memory holders = handler.getHolders();
        
        for (uint i = 0; i < holders.length; i++) {
            sum += token.balanceOf(holders[i]);
        }
        
        assertEq(sum, token.totalSupply());
    }
}
```

### 5. Security Testing

**Approaches**:
- **Static Analysis**: Slither, MythX for smart contracts
- **Formal Verification**: Certora for critical functions
- **Penetration Testing**: Third-party security audits
- **Bug Bounty**: Ongoing program with HackerOne

**Critical Functions for Formal Verification**:
- Token transfer logic
- Escrow release logic
- Voting power calculation
- Bridge lock/mint logic
- Multisig execution logic

### 6. Performance Testing

**Load Testing**:
- Simulate 10,000 concurrent users
- Test payment processing throughput (target: 100 payments/second)
- Test API response times (target: p95 < 500ms)

**Tools**: k6, Artillery

**Blockchain Performance**:
- Gas optimization (target: < 100k gas per token transfer)
- Batch operations where possible
- L2 deployment for high-frequency operations

### 7. Compliance Testing

**Automated Compliance Checks**:
- KYC/AML workflow validation
- Jurisdiction rule enforcement
- Sanctions screening accuracy
- Audit trail completeness

**Manual Compliance Review**:
- Legal document generation
- Regulatory report accuracy
- Cross-border transaction compliance

### Test Coverage Goals

- **Unit Tests**: 90% code coverage
- **Integration Tests**: All critical user flows
- **Property Tests**: All 88 correctness properties
- **Smart Contracts**: 100% branch coverage
- **E2E Tests**: Top 20 user journeys

### Continuous Integration

```yaml
# .github/workflows/test.yml
name: Test Suite

on: [push, pull_request]

jobs:
  unit-tests:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2
      - name: Run Unit Tests
        run: npm run test:unit
      - name: Upload Coverage
        uses: codecov/codecov-action@v2
  
  property-tests:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2
      - name: Run Property Tests
        run: npm run test:property
        timeout-minutes: 30
  
  contract-tests:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2
      - name: Run Foundry Tests
        run: forge test -vvv
      - name: Run Invariant Tests
        run: forge test --match-test invariant -vvv
  
  integration-tests:
    runs-on: ubuntu-latest
    services:
      postgres:
        image: postgres:14
      redis:
        image: redis:7
    steps:
      - uses: actions/checkout@v2
      - name: Run Integration Tests
        run: npm run test:integration
```

### Testing Best Practices

1. **Test Isolation**: Each test should be independent and not rely on other tests
2. **Test Data**: Use factories and fixtures for consistent test data
3. **Mocking**: Mock external services (KYC providers, oracles) for unit tests
4. **Determinism**: Property tests should use seeded random generators for reproducibility
5. **Fast Feedback**: Unit tests should run in < 5 minutes
6. **Clear Assertions**: Use descriptive assertion messages
7. **Test Documentation**: Each property test must reference its design document property number

