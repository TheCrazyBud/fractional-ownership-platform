// Asset Types
export enum AssetType {
  REAL_ESTATE = "REAL_ESTATE",
  VEHICLE = "VEHICLE",
  MACHINERY = "MACHINERY",
  ART = "ART",
  BUSINESS = "BUSINESS",
  DIGITAL = "DIGITAL",
}

export enum VerificationStatus {
  PENDING = "PENDING",
  IN_PROGRESS = "IN_PROGRESS",
  VERIFIED = "VERIFIED",
  REJECTED = "REJECTED",
}

export interface Asset {
  id: string;
  assetType: AssetType;
  title: string;
  description: string;
  valuation: number;
  location: {
    country: string;
    state?: string;
    city?: string;
  };
  fractionCount: number;
  availableFractions: number;
  ownershipContractAddress: string;
  verificationStatus: VerificationStatus;
  createdAt: string;
  updatedAt: string;
}

// User Types
export enum KYCStatus {
  PENDING = "PENDING",
  APPROVED = "APPROVED",
  REJECTED = "REJECTED",
  EXPIRED = "EXPIRED",
}

export interface User {
  id: string;
  email: string;
  walletAddresses: WalletAddress[];
  kycStatus: KYCStatus;
  jurisdiction: {
    country: string;
    state?: string;
  };
  createdAt: string;
}

export enum WalletChain {
  SOLANA = "SOLANA",
  ETHEREUM = "ETHEREUM",
  BITCOIN = "BITCOIN",
}

export interface WalletAddress {
  address: string;
  chain: WalletChain | string;
  verified: boolean;
  addedAt: string;
}

// Payment Types
export enum PaymentChain {
  BITCOIN = "BITCOIN",
  ETHEREUM = "ETHEREUM",
  SOLANA = "SOLANA",
}

export enum PaymentStatus {
  PENDING = "PENDING",
  DETECTED = "DETECTED",
  CONFIRMING = "CONFIRMING",
  CONFIRMED = "CONFIRMED",
  COMPLETED = "COMPLETED",
  FAILED = "FAILED",
  REFUNDED = "REFUNDED",
}

export interface PaymentAddress {
  paymentId: string;
  address: string;
  chain: PaymentChain;
  amountRequired: {
    chain: PaymentChain;
    amount: string;
    decimals: number;
  };
  expiresAt: string;
  priceSnapshot: {
    btcUsd: number;
    ethUsd: number;
    solUsd: number;
    timestamp: string;
  };
}

// Governance Types
export enum ProposalType {
  MAINTENANCE = "MAINTENANCE",
  USAGE_SCHEDULING = "USAGE_SCHEDULING",
  ASSET_SALE = "ASSET_SALE",
  FEE_ADJUSTMENT = "FEE_ADJUSTMENT",
  GOVERNANCE_CHANGE = "GOVERNANCE_CHANGE",
}

export enum ProposalStatus {
  ACTIVE = "ACTIVE",
  PASSED = "PASSED",
  REJECTED = "REJECTED",
  EXECUTED = "EXECUTED",
  CANCELLED = "CANCELLED",
}

export interface Proposal {
  id: string;
  assetId: string;
  proposalType: ProposalType;
  title: string;
  description: string;
  proposer: string;
  votingStartTime: string;
  votingEndTime: string;
  status: ProposalStatus;
  voteTally: {
    totalVotingPower: number;
    votesFor: number;
    votesAgainst: number;
    quorumRequired: number;
    quorumReached: boolean;
    passed: boolean;
  };
}

// Portfolio Types
export interface PortfolioAsset {
  assetId: string;
  assetTitle: string;
  fractionCount: number;
  ownershipPercentage: number;
  currentValueUsd: number;
  purchasePriceUsd: number;
  revenueReceived: number;
  feesPaid: number;
}

export interface Portfolio {
  userId: string;
  totalValueUsd: number;
  assets: PortfolioAsset[];
  totalRevenue: number;
  totalFeesPaid: number;
}

// KYC Types
export interface KYCInitiationResponse {
  applicant_id: string;
  access_token: string;
  sdk_url: string;
}

export interface KYCStatusResponse {
  user_id: string;
  kyc_status: KYCStatus;
  applicant_id?: string;
  verified_at?: string;
  rejection_reason?: string;
}

export interface KYCRecord {
  applicant_id: string;
  inspection_id?: string;
  status: KYCStatus;
  review_status?: string;
  review_result?: {
    review_answer?: string;
    reject_labels?: string[];
    review_reject_type?: string;
  };
  webhook_type?: string;
  verified_at?: string;
  created_at: string;
}

// Market Types
export enum OrderStatus {
  ACTIVE = "ACTIVE",
  FILLED = "FILLED",
  CANCELLED = "CANCELLED",
  EXPIRED = "EXPIRED",
}

export interface MarketOrder {
  id: string;
  assetId: string;
  assetTitle: string;
  sellerAddress: string;
  fractionCount: number;
  pricePerFraction: number;
  totalPrice: number;
  paymentToken: string;
  status: OrderStatus;
  createdAt: string;
  expiresAt?: string;
  filledAt?: string;
  buyerAddress?: string;
}

export interface OrderBookEntry {
  pricePerFraction: number;
  totalFractions: number;
  orderCount: number;
}

export interface OrderBook {
  assetId: string;
  assetTitle: string;
  sellOrders: OrderBookEntry[];
  lastTradePrice?: number;
  volume24h: number;
  priceChange24h: number;
}

export interface Trade {
  id: string;
  assetId: string;
  assetTitle: string;
  sellerAddress: string;
  buyerAddress: string;
  fractionCount: number;
  pricePerFraction: number;
  totalPrice: number;
  paymentToken: string;
  timestamp: string;
  txHash?: string;
}
