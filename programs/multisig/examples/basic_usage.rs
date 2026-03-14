/// Example demonstrating basic MultiSig program usage
/// 
/// This example shows how to:
/// 1. Initialize a multisig wallet
/// 2. Submit a transaction
/// 3. Confirm the transaction
/// 4. Execute the transaction
///
/// Run with: cargo run --example basic_usage

use anchor_lang::prelude::*;
use multisig::state::TransactionAccount;

fn main() {
    println!("MultiSig Program - Basic Usage Example");
    println!("======================================\n");

    // Example 1: Initialize a 2-of-3 multisig
    println!("Example 1: Initialize a 2-of-3 multisig");
    println!("---------------------------------------");
    println!("Owners:");
    println!("  - Owner 1: Alice");
    println!("  - Owner 2: Bob");
    println!("  - Owner 3: Charlie");
    println!("Threshold: 2 (any 2 owners must approve)\n");

    // Example 2: Submit a transaction
    println!("Example 2: Submit a transaction");
    println!("--------------------------------");
    println!("Alice submits a transaction to transfer tokens");
    println!("Status: Pending (1/2 confirmations - Alice auto-confirmed)\n");

    // Example 3: Confirm transaction
    println!("Example 3: Confirm transaction");
    println!("------------------------------");
    println!("Bob confirms the transaction");
    println!("Status: Ready to execute (2/2 confirmations)\n");

    // Example 4: Execute transaction
    println!("Example 4: Execute transaction");
    println!("------------------------------");
    println!("Anyone can now execute the transaction");
    println!("Transaction executed successfully!\n");

    // Example 5: Owner management
    println!("Example 5: Owner management");
    println!("---------------------------");
    println!("To add a new owner (Dave):");
    println!("1. Submit add_owner transaction");
    println!("2. Get 2 confirmations");
    println!("3. Execute the transaction");
    println!("Result: Dave is now an owner (4 total owners)\n");

    // Example 6: Change threshold
    println!("Example 6: Change threshold");
    println!("---------------------------");
    println!("To change threshold from 2 to 3:");
    println!("1. Submit change_threshold transaction");
    println!("2. Get 2 confirmations (current threshold)");
    println!("3. Execute the transaction");
    println!("Result: New threshold is 3 (3-of-4 multisig)\n");

    // Code snippets
    println!("Code Snippets");
    println!("=============\n");

    println!("Initialize:");
    println!("```rust");
    println!("let owners = vec![alice.pubkey(), bob.pubkey(), charlie.pubkey()];");
    println!("let threshold = 2;");
    println!("multisig::initialize(ctx, owners, threshold)?;");
    println!("```\n");

    println!("Submit Transaction:");
    println!("```rust");
    println!("let tx_accounts = vec![");
    println!("    TransactionAccount {{");
    println!("        pubkey: recipient,");
    println!("        is_signer: false,");
    println!("        is_writable: true,");
    println!("    }}");
    println!("];");
    println!("multisig::submit_transaction(ctx, program_id, tx_accounts, data)?;");
    println!("```\n");

    println!("Confirm Transaction:");
    println!("```rust");
    println!("multisig::confirm_transaction(ctx)?;");
    println!("```\n");

    println!("Execute Transaction:");
    println!("```rust");
    println!("multisig::execute_transaction(ctx)?;");
    println!("```\n");

    println!("Security Features:");
    println!("- ✓ Threshold enforcement (M-of-N signatures required)");
    println!("- ✓ Owner validation (only owners can confirm)");
    println!("- ✓ Double-execution prevention");
    println!("- ✓ Confirmation revocation (before execution)");
    println!("- ✓ PDA-based security");
    println!("- ✓ Owner management via multisig execution");
}
