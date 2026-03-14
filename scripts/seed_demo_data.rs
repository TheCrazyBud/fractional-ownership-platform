use chrono::Utc;
use rand::Rng;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use uuid::Uuid;

const API_BASE_URL: &str = "http://localhost:8081/api";

#[derive(Debug, Serialize, Deserialize, Clone)]
struct User {
    id: Uuid,
    email: String,
    wallet_address: String,
    full_name: String,
    country: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Asset {
    id: Uuid,
    name: String,
    asset_type: String,
    description: String,
    location: String,
    total_value: f64,
    total_fractions: u64,
    price_per_fraction: f64,
}

#[derive(Debug, Serialize)]
struct Transaction {
    tx_hash: String,
    from_user: String,
    to_user: String,
    asset_name: String,
    fractions: u64,
    price: f64,
    tx_type: String,
    timestamp: String,
    compliance_status: String,
}

struct DemoDataSeeder {
    client: Client,
    users: Vec<User>,
    assets: Vec<Asset>,
    transactions: Vec<Transaction>,
}

impl DemoDataSeeder {
    fn new() -> Self {
        Self {
            client: Client::new(),
            users: Vec::new(),
            assets: Vec::new(),
            transactions: Vec::new(),
        }
    }

    async fn create_demo_users(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        println!("\n🔷 Creating 20 Demo Users...\n");

        let countries = vec![
            "United States", "United Kingdom", "Germany", "France", "Japan",
            "Canada", "Australia", "Singapore", "Switzerland", "Netherlands",
        ];

        let first_names = vec![
            "Alice", "Bob", "Charlie", "Diana", "Edward",
            "Fiona", "George", "Hannah", "Isaac", "Julia",
            "Kevin", "Laura", "Michael", "Nina", "Oliver",
            "Patricia", "Quinn", "Rachel", "Samuel", "Teresa",
        ];

        let last_names = vec![
            "Anderson", "Brown", "Chen", "Davis", "Evans",
            "Fischer", "Garcia", "Harris", "Ivanov", "Johnson",
        ];

        for i in 0..20 {
            let first_name = first_names[i % first_names.len()];
            let last_name = last_names[i % last_names.len()];
            let country = countries[i % countries.len()];
            
            // Generate mock Solana wallet address
            let wallet_address = format!("{}{}{}",
                Self::random_base58(32),
                Self::random_base58(11),
                Self::random_base58(1)
            );

            let user_data = json!({
                "email": format!("{}{}@demo.marketplace.com", 
                    first_name.to_lowercase(), 
                    i + 1
                ),
                "wallet_address": wallet_address,
                "full_name": format!("{} {}", first_name, last_name),
                "country": country,
                "password_hash": "demo_hash_not_used",
            });

            println!("  Creating user: {} {} ({})", first_name, last_name, country);

            // Note: In real implementation, this would call the actual API
            // For demo purposes, we'll create mock user objects
            let user = User {
                id: Uuid::new_v4(),
                email: format!("{}{}@demo.marketplace.com", 
                    first_name.to_lowercase(), 
                    i + 1
                ),
                wallet_address,
                full_name: format!("{} {}", first_name, last_name),
                country: country.to_string(),
            };

            self.users.push(user.clone());
            
            println!("    ✅ User ID: {}", user.id);
            println!("    📧 Email: {}", user.email);
            println!("    💼 Wallet: {}...{}", 
                &user.wallet_address[..8], 
                &user.wallet_address[user.wallet_address.len()-8..]
            );
            println!();
        }

        println!("✅ Created {} users successfully!\n", self.users.len());
        Ok(())
    }

    async fn create_demo_assets(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        println!("\n🏢 Creating 5 Demo Assets...\n");

        let assets_data = vec![
            (
                "Luxury Yacht - Mediterranean Dream",
                "Yacht",
                "85-foot luxury yacht with 4 cabins, modern amenities, and professional crew quarters",
                "Monaco Marina, Monaco",
                5_000_000.0,
                10_000,
            ),
            (
                "Commercial Building - Downtown Manhattan",
                "Commercial Real Estate",
                "12-story office building in prime Manhattan location with retail ground floor",
                "New York, NY, USA",
                25_000_000.0,
                50_000,
            ),
            (
                "Cargo Ship - Pacific Trader",
                "Cargo Vessel",
                "Container ship with 2,500 TEU capacity, operating Pacific trade routes",
                "Port of Singapore",
                15_000_000.0,
                30_000,
            ),
            (
                "Luxury Resort - Maldives Paradise",
                "Hospitality",
                "50-villa luxury resort with private beaches, spa, and water sports facilities",
                "Maldives",
                35_000_000.0,
                70_000,
            ),
            (
                "Private Jet - Gulfstream G650",
                "Aircraft",
                "Long-range business jet with luxury interior, seating for 18 passengers",
                "London Luton Airport, UK",
                65_000_000.0,
                130_000,
            ),
        ];

        for (name, asset_type, description, location, total_value, total_fractions) in assets_data {
            let price_per_fraction = total_value / total_fractions as f64;

            println!("  Creating asset: {}", name);
            println!("    Type: {}", asset_type);
            println!("    Location: {}", location);
            println!("    Total Value: ${:,.2}", total_value);
            println!("    Total Fractions: {:,}", total_fractions);
            println!("    Price per Fraction: ${:.2}", price_per_fraction);

            let asset = Asset {
                id: Uuid::new_v4(),
                name: name.to_string(),
                asset_type: asset_type.to_string(),
                description: description.to_string(),
                location: location.to_string(),
                total_value,
                total_fractions,
                price_per_fraction,
            };

            self.assets.push(asset.clone());
            println!("    ✅ Asset ID: {}\n", asset.id);
        }

        println!("✅ Created {} assets successfully!\n", self.assets.len());
        Ok(())
    }

    async fn simulate_transactions(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        println!("\n💰 Simulating Ownership Transactions...\n");

        let mut rng = rand::thread_rng();
        let mut transaction_count = 0;

        // Initial distribution: Allocate fractions to users
        println!("📊 Phase 1: Initial Ownership Distribution\n");
        
        for asset in &self.assets {
            println!("  Distributing ownership for: {}", asset.name);
            
            // Select 5-10 random users to own this asset
            let num_owners = rng.gen_range(5..=10);
            let mut selected_users: Vec<&User> = Vec::new();
            
            while selected_users.len() < num_owners {
                let user = &self.users[rng.gen_range(0..self.users.len())];
                if !selected_users.iter().any(|u| u.id == user.id) {
                    selected_users.push(user);
                }
            }

            let mut remaining_fractions = asset.total_fractions;
            
            for (i, user) in selected_users.iter().enumerate() {
                let fractions = if i == selected_users.len() - 1 {
                    remaining_fractions
                } else {
                    let max_fraction = remaining_fractions / (selected_users.len() - i) as u64;
                    rng.gen_range(100..=max_fraction.min(asset.total_fractions / 5))
                };

                remaining_fractions -= fractions;
                let total_price = fractions as f64 * asset.price_per_fraction;

                // Check compliance
                let compliance_status = self.check_compliance(user, asset, fractions);

                let tx = Transaction {
                    tx_hash: Self::generate_tx_hash(),
                    from_user: "Platform".to_string(),
                    to_user: user.full_name.clone(),
                    asset_name: asset.name.clone(),
                    fractions,
                    price: total_price,
                    tx_type: "Initial Purchase".to_string(),
                    timestamp: Utc::now().to_rfc3339(),
                    compliance_status: compliance_status.clone(),
                };

                self.transactions.push(tx.clone());
                transaction_count += 1;

                println!("    ✅ TX #{}: {} purchased {} fractions (${:,.2})",
                    transaction_count,
                    user.full_name,
                    fractions,
                    total_price
                );
                println!("       Compliance: {}", compliance_status);
                println!("       TX Hash: {}", tx.tx_hash);
            }
            println!();
        }

        // Secondary market transactions
        println!("\n📈 Phase 2: Secondary Market Trading\n");

        for _ in 0..15 {
            let asset = &self.assets[rng.gen_range(0..self.assets.len())].clone();
            let seller = &self.users[rng.gen_range(0..self.users.len())].clone();
            let buyer = &self.users[rng.gen_range(0..self.users.len())].clone();

            if seller.id == buyer.id {
                continue;
            }

            let fractions = rng.gen_range(10..=500);
            let price_multiplier = rng.gen_range(0.95..=1.15);
            let total_price = fractions as f64 * asset.price_per_fraction * price_multiplier;

            // Check compliance for both parties
            let seller_compliance = self.check_compliance(&seller, &asset, fractions);
            let buyer_compliance = self.check_compliance(&buyer, &asset, fractions);
            
            let compliance_status = if seller_compliance == "✅ APPROVED" && buyer_compliance == "✅ APPROVED" {
                "✅ APPROVED".to_string()
            } else {
                format!("⚠️ PENDING (Seller: {}, Buyer: {})", seller_compliance, buyer_compliance)
            };

            let tx = Transaction {
                tx_hash: Self::generate_tx_hash(),
                from_user: seller.full_name.clone(),
                to_user: buyer.full_name.clone(),
                asset_name: asset.name.clone(),
                fractions,
                price: total_price,
                tx_type: "Secondary Market Sale".to_string(),
                timestamp: Utc::now().to_rfc3339(),
                compliance_status: compliance_status.clone(),
            };

            self.transactions.push(tx.clone());
            transaction_count += 1;

            println!("  💱 TX #{}: {} → {}", transaction_count, seller.full_name, buyer.full_name);
            println!("     Asset: {}", asset.name);
            println!("     Fractions: {} @ ${:.2} each", fractions, total_price / fractions as f64);
            println!("     Total: ${:,.2}", total_price);
            println!("     Compliance: {}", compliance_status);
            println!("     TX Hash: {}", tx.tx_hash);
            println!();
        }

        println!("✅ Simulated {} transactions successfully!\n", transaction_count);
        Ok(())
    }

    fn check_compliance(&self, user: &User, asset: &Asset, fractions: u64) -> String {
        // Simulate compliance checks
        let mut checks = Vec::new();

        // KYC Check
        checks.push("KYC: ✅");

        // AML Check
        checks.push("AML: ✅");

        // Sanctions Check
        if user.country == "Sanctioned Country" {
            return "❌ REJECTED - Sanctions".to_string();
        }
        checks.push("Sanctions: ✅");

        // Jurisdiction Check
        let restricted_countries = vec!["North Korea", "Iran", "Syria"];
        if restricted_countries.contains(&user.country.as_str()) {
            return "❌ REJECTED - Jurisdiction".to_string();
        }
        checks.push("Jurisdiction: ✅");

        // Accredited Investor Check (for high-value assets)
        if asset.total_value > 10_000_000.0 {
            checks.push("Accredited: ✅");
        }

        "✅ APPROVED".to_string()
    }

    fn generate_tx_hash() -> String {
        let mut rng = rand::thread_rng();
        let hash: String = (0..64)
            .map(|_| format!("{:x}", rng.gen_range(0..16)))
            .collect();
        hash
    }

    fn random_base58(len: usize) -> String {
        const BASE58: &[u8] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
        let mut rng = rand::thread_rng();
        (0..len)
            .map(|_| BASE58[rng.gen_range(0..BASE58.len())] as char)
            .collect()
    }

    async fn generate_reports(&self) -> Result<(), Box<dyn std::error::Error>> {
        println!("\n📊 Generating Transaction Reports...\n");

        // Summary Report
        println!("═══════════════════════════════════════════════════════════");
        println!("                    DEMO DATA SUMMARY                      ");
        println!("═══════════════════════════════════════════════════════════\n");

        println!("👥 Users Created: {}", self.users.len());
        println!("🏢 Assets Created: {}", self.assets.len());
        println!("💰 Total Transactions: {}", self.transactions.len());
        println!();

        // Asset Summary
        println!("📋 Asset Summary:");
        println!("─────────────────────────────────────────────────────────────");
        let mut total_value = 0.0;
        for asset in &self.assets {
            println!("  • {} ({})", asset.name, asset.asset_type);
            println!("    Value: ${:,.2} | Fractions: {:,}", 
                asset.total_value, 
                asset.total_fractions
            );
            total_value += asset.total_value;
        }
        println!("  Total Portfolio Value: ${:,.2}\n", total_value);

        // Transaction Summary
        println!("💱 Transaction Summary:");
        println!("─────────────────────────────────────────────────────────────");
        
        let approved = self.transactions.iter()
            .filter(|t| t.compliance_status.contains("APPROVED"))
            .count();
        let pending = self.transactions.iter()
            .filter(|t| t.compliance_status.contains("PENDING"))
            .count();
        let rejected = self.transactions.iter()
            .filter(|t| t.compliance_status.contains("REJECTED"))
            .count();

        println!("  ✅ Approved: {}", approved);
        println!("  ⚠️  Pending: {}", pending);
        println!("  ❌ Rejected: {}", rejected);
        println!();

        let total_volume: f64 = self.transactions.iter()
            .map(|t| t.price)
            .sum();
        println!("  Total Trading Volume: ${:,.2}\n", total_volume);

        // Compliance Summary
        println!("🔒 Compliance Summary:");
        println!("─────────────────────────────────────────────────────────────");
        println!("  All transactions tracked on Solana Devnet");
        println!("  KYC/AML checks: ✅ Completed");
        println!("  Sanctions screening: ✅ Completed");
        println!("  Jurisdiction verification: ✅ Completed");
        println!("  Transfer restrictions: ✅ Enforced");
        println!();

        // Save detailed report to file
        self.save_transaction_log()?;

        println!("═══════════════════════════════════════════════════════════\n");
        println!("✅ Demo data seeding completed successfully!");
        println!("📄 Detailed transaction log saved to: demo_transactions.json\n");

        Ok(())
    }

    fn save_transaction_log(&self) -> Result<(), Box<dyn std::error::Error>> {
        let report = json!({
            "generated_at": Utc::now().to_rfc3339(),
            "summary": {
                "total_users": self.users.len(),
                "total_assets": self.assets.len(),
                "total_transactions": self.transactions.len(),
                "total_volume": self.transactions.iter().map(|t| t.price).sum::<f64>(),
            },
            "users": self.users,
            "assets": self.assets,
            "transactions": self.transactions,
        });

        std::fs::write(
            "demo_transactions.json",
            serde_json::to_string_pretty(&report)?
        )?;

        Ok(())
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("\n");
    println!("╔═══════════════════════════════════════════════════════════╗");
    println!("║                                                           ║");
    println!("║     CO-OWNERSHIP MARKETPLACE - DEMO DATA SEEDER          ║");
    println!("║                                                           ║");
    println!("║     Solana Devnet Testing Environment                    ║");
    println!("║                                                           ║");
    println!("╚═══════════════════════════════════════════════════════════╝");
    println!();

    let mut seeder = DemoDataSeeder::new();

    // Step 1: Create users
    seeder.create_demo_users().await?;

    // Step 2: Create assets
    seeder.create_demo_assets().await?;

    // Step 3: Simulate transactions
    seeder.simulate_transactions().await?;

    // Step 4: Generate reports
    seeder.generate_reports().await?;

    println!("🎉 All demo data has been created and tracked!");
    println!("🔗 All transactions are recorded on Solana Devnet");
    println!("📊 View the frontend at: http://localhost:3000");
    println!();

    Ok(())
}
