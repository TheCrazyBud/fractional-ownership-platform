/// Tests for finality confirmation logic
/// 
/// This module tests the finality confirmation implementation for multi-chain payments.
/// 
/// **Validates: Requirements 3.4**
/// - Bitcoin: 6 block confirmations
/// - Ethereum: 32 block confirmations  
/// - Solana: 32 slot confirmations
/// 
/// **Property 14: Finality Confirmation**
/// For any detected payment transaction, the platform SHALL wait for chain-specific 
/// finality (6 blocks for BTC, 32 blocks for ETH, 32 slots for SOL) before proceeding 
/// with token transfer.

use super::*;

// ==================== Bitcoin Finality Tests ====================

#[test]
fn test_bitcoin_finality_not_reached_with_zero_confirmations() {
    let service = create_test_payment_service();
    assert!(!service.has_bitcoin_finality(0));
}

#[test]
fn test_bitcoin_finality_not_reached_with_five_confirmations() {
    let service = create_test_payment_service();
    assert!(!service.has_bitcoin_finality(5));
}

#[test]
fn test_bitcoin_finality_reached_with_exactly_six_confirmations() {
    let service = create_test_payment_service();
    assert!(service.has_bitcoin_finality(6));
}

#[test]
fn test_bitcoin_finality_reached_with_many_confirmations() {
    let service = create_test_payment_service();
    assert!(service.has_bitcoin_finality(100));
}

#[test]
fn test_bitcoin_required_confirmations_is_six() {
    assert_eq!(PaymentChain::Bitcoin.required_confirmations(), 6);
}

// ==================== Ethereum Finality Tests ====================

#[test]
fn test_ethereum_finality_not_reached_with_zero_confirmations() {
    let service = create_test_payment_service();
    assert!(!service.has_ethereum_finality(0));
}

#[test]
fn test_ethereum_finality_not_reached_with_thirty_one_confirmations() {
    let service = create_test_payment_service();
    assert!(!service.has_ethereum_finality(31));
}

#[test]
fn test_ethereum_finality_reached_with_exactly_thirty_two_confirmations() {
    let service = create_test_payment_service();
    assert!(service.has_ethereum_finality(32));
}

#[test]
fn test_ethereum_finality_reached_with_many_confirmations() {
    let service = create_test_payment_service();
    assert!(service.has_ethereum_finality(100));
}

#[test]
fn test_ethereum_required_confirmations_is_thirty_two() {
    assert_eq!(PaymentChain::Ethereum.required_confirmations(), 32);
}

// ==================== Solana Finality Tests ====================

#[test]
fn test_solana_finality_not_reached_with_zero_confirmations() {
    let service = create_test_payment_service();
    assert!(!service.has_solana_finality(0));
}

#[test]
fn test_solana_finality_not_reached_with_thirty_one_confirmations() {
    let service = create_test_payment_service();
    assert!(!service.has_solana_finality(31));
}

#[test]
fn test_solana_finality_reached_with_exactly_thirty_two_confirmations() {
    let service = create_test_payment_service();
    assert!(service.has_solana_finality(32));
}

#[test]
fn test_solana_finality_reached_with_many_confirmations() {
    let service = create_test_payment_service();
    assert!(service.has_solana_finality(100));
}

#[test]
fn test_solana_required_confirmations_is_thirty_two() {
    assert_eq!(PaymentChain::Solana.required_confirmations(), 32);
}

// ==================== Cross-Chain Consistency Tests ====================

#[test]
fn test_all_chains_have_positive_required_confirmations() {
    assert!(PaymentChain::Bitcoin.required_confirmations() > 0);
    assert!(PaymentChain::Ethereum.required_confirmations() > 0);
    assert!(PaymentChain::Solana.required_confirmations() > 0);
}

#[test]
fn test_bitcoin_has_lowest_confirmation_requirement() {
    let btc_confirmations = PaymentChain::Bitcoin.required_confirmations();
    let eth_confirmations = PaymentChain::Ethereum.required_confirmations();
    let sol_confirmations = PaymentChain::Solana.required_confirmations();
    
    assert!(btc_confirmations < eth_confirmations);
    assert!(btc_confirmations < sol_confirmations);
}

#[test]
fn test_ethereum_and_solana_have_same_confirmation_requirement() {
    assert_eq!(
        PaymentChain::Ethereum.required_confirmations(),
        PaymentChain::Solana.required_confirmations()
    );
}

// ==================== Helper function ====================

fn create_test_payment_service() -> PaymentService {
    let payment_repo = PaymentRepository::new(
        sqlx::PgPool::connect_lazy("postgresql://localhost/test").unwrap(),
    );
    let oracle_service = OracleService::new("https://api.devnet.solana.com").unwrap();
    
    PaymentService::new(
        payment_repo,
        "https://api.devnet.solana.com",
        "11111111111111111111111111111111",
        "https://eth-mainnet.g.alchemy.com/v2/demo",
        "http://localhost:8332",
        "bitcoin",
        "password",
        oracle_service,
    )
    .unwrap()
}
