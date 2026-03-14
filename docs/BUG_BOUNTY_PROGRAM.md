# Bug Bounty Program - Universal Co-Ownership Marketplace

## Program Overview

The Universal Co-Ownership Marketplace Bug Bounty Program rewards security researchers for responsibly disclosing vulnerabilities in our platform. We believe in working with the security community to keep our users safe.

**Program Status**: 🟢 Active  
**Platform**: Immunefi  
**Program URL**: https://immunefi.com/bounty/co-ownership-marketplace/ (to be created)

## Scope

### In-Scope Assets

#### Smart Contracts (Critical)
- **OwnershipToken Program** (Solana)
  - Program ID: `[To be deployed]`
  - Repository: `programs/ownership-token/`
  - Functions: Token minting, transfers, revenue distribution, governance

- **Escrow Program** (Solana)
  - Program ID: `[To be deployed]`
  - Repository: `programs/escrow/`
  - Functions: Sell orders, buy orders, token locking, proceeds distribution

- **Governance Program** (Solana)
  - Program ID: `[To be deployed]`
  - Repository: `programs/governance/`
  - Functions: Proposal creation, voting, execution, quorum checking

- **MultiSig Program** (Solana)
  - Program ID: `[To be deployed]`
  - Repository: `programs/multisig/`
  - Functions: Transaction submission, confirmation, execution, owner management

#### Backend Services (High)
- **API Endpoints**: `https://api.co-ownership-marketplace.com`
- **Authentication Service**: JWT, wallet signature verification
- **Payment Service**: Multi-chain payment monitoring (BTC, ETH, SOL)
- **Compliance Service**: KYC/AML integration
- **Oracle Integration**: Price feeds, aggregation

#### Frontend Applications (Medium)
- **Web Application**: `https://co-ownership-marketplace.com`
- **Mobile Applications**: iOS and Android (when released)

### Out-of-Scope

- Third-party services (Sumsub, Chainalysis, etc.)
- Social engineering attacks
- Physical attacks
- Denial of Service (DoS/DDoS) attacks
- Spam or social media accounts
- Previously disclosed vulnerabilities
- Vulnerabilities in dependencies (unless exploitable in our context)

## Rewards

### Smart Contract Vulnerabilities

| Severity | Description | Reward |
|----------|-------------|--------|
| **Critical** | Direct theft of funds, unauthorized token minting, governance takeover | $50,000 - $500,000 |
| **High** | Temporary freezing of funds, unauthorized access to sensitive functions | $10,000 - $50,000 |
| **Medium** | Griefing attacks, incorrect calculations, state manipulation | $2,000 - $10,000 |
| **Low** | Best practice violations, gas optimizations | $500 - $2,000 |

### Backend/API Vulnerabilities

| Severity | Description | Reward |
|----------|-------------|--------|
| **Critical** | RCE, SQL injection leading to data breach, authentication bypass | $20,000 - $100,000 |
| **High** | Privilege escalation, unauthorized data access, payment manipulation | $5,000 - $20,000 |
| **Medium** | XSS, CSRF, information disclosure | $1,000 - $5,000 |
| **Low** | Rate limiting bypass, minor information leaks | $250 - $1,000 |

### Frontend Vulnerabilities

| Severity | Description | Reward |
|----------|-------------|--------|
| **Critical** | Wallet draining, unauthorized transactions | $10,000 - $50,000 |
| **High** | Session hijacking, stored XSS | $2,000 - $10,000 |
| **Medium** | Reflected XSS, CSRF | $500 - $2,000 |
| **Low** | UI bugs with security implications | $100 - $500 |

## Severity Classification

### Critical
- Direct loss of funds
- Unauthorized token minting/burning
- Complete authentication bypass
- Remote code execution
- Governance takeover

### High
- Temporary freezing of funds
- Unauthorized access to admin functions
- Privilege escalation
- Significant data breach
- Payment manipulation

### Medium
- Griefing attacks
- Incorrect calculations affecting users
- Information disclosure
- XSS/CSRF vulnerabilities
- Rate limiting bypass

### Low
- Best practice violations
- Minor information leaks
- Gas optimization issues
- UI bugs with security implications

## Submission Guidelines

### Required Information

1. **Vulnerability Description**
   - Clear explanation of the vulnerability
   - Affected component(s)
   - Potential impact

2. **Proof of Concept (PoC)**
   - Step-by-step reproduction instructions
   - Code snippets or scripts
   - Screenshots/videos if applicable
   - Test environment details

3. **Suggested Fix** (optional but appreciated)
   - Proposed remediation
   - Code patches if available

### Submission Process

1. **Submit via Immunefi**: https://immunefi.com/bounty/co-ownership-marketplace/
2. **Email**: security@co-ownership-marketplace.com (PGP key available)
3. **Encrypted Communication**: Use our PGP key for sensitive information

### Response Timeline

- **Initial Response**: Within 24 hours
- **Triage**: Within 72 hours
- **Fix Timeline**: Varies by severity
  - Critical: 24-48 hours
  - High: 3-7 days
  - Medium: 7-14 days
  - Low: 14-30 days
- **Reward Payment**: Within 14 days of fix deployment

## Rules and Guidelines

### Responsible Disclosure

1. **Do Not**:
   - Exploit the vulnerability beyond what's necessary for PoC
   - Access, modify, or delete user data
   - Disrupt service availability
   - Publicly disclose the vulnerability before it's fixed
   - Demand payment or ransom

2. **Do**:
   - Report vulnerabilities promptly
   - Provide detailed information
   - Allow reasonable time for fixes
   - Maintain confidentiality
   - Follow responsible disclosure practices

### Eligibility

- Must be the first to report the vulnerability
- Must follow responsible disclosure guidelines
- Must not be a current or former employee/contractor
- Must not be on sanctions lists
- Must comply with all applicable laws

### Disqualifications

- Vulnerabilities already known to the team
- Vulnerabilities discovered through illegal activities
- Social engineering or phishing attacks
- DoS/DDoS attacks
- Spam or automated scanning without permission
- Vulnerabilities in out-of-scope assets

## Testing Guidelines

### Allowed Testing

- **Devnet/Testnet**: Full testing allowed
  - Solana Devnet
  - Ethereum Goerli/Sepolia
  - Bitcoin Testnet

- **Staging Environment**: Limited testing with permission
  - Contact security@co-ownership-marketplace.com first

- **Production**: Read-only testing only
  - No active exploitation
  - No data modification
  - No service disruption

### Test Accounts

We provide test accounts for security researchers:
- Email: researcher@test.co-ownership-marketplace.com
- Testnet tokens available upon request
- Sandbox environment access

## Common Vulnerability Examples

### Smart Contracts

1. **Reentrancy Attacks**
   - Check for reentrancy in token transfers
   - Verify state updates before external calls

2. **Integer Overflow/Underflow**
   - Test arithmetic operations
   - Check for proper SafeMath usage

3. **Access Control**
   - Test unauthorized function calls
   - Verify role-based permissions

4. **Front-Running**
   - Test transaction ordering dependencies
   - Check for MEV vulnerabilities

### Backend/API

1. **Authentication Bypass**
   - Test JWT validation
   - Check wallet signature verification
   - Test session management

2. **SQL Injection**
   - Test all input parameters
   - Check parameterized queries

3. **Authorization Issues**
   - Test horizontal privilege escalation
   - Test vertical privilege escalation
   - Check RBAC implementation

4. **Payment Manipulation**
   - Test oracle price manipulation
   - Check payment verification logic
   - Test double-spend prevention

### Frontend

1. **XSS Vulnerabilities**
   - Test input sanitization
   - Check output encoding
   - Test stored XSS in user content

2. **Wallet Integration**
   - Test transaction signing
   - Check for malicious transaction injection
   - Verify transaction details display

## Contact Information

- **Security Email**: security@co-ownership-marketplace.com
- **PGP Key**: [To be published]
- **Immunefi**: https://immunefi.com/bounty/co-ownership-marketplace/
- **Discord**: #security-research (invite-only)

## Legal

### Safe Harbor

We commit to:
- Not pursue legal action against researchers who follow these guidelines
- Work with researchers to understand and fix vulnerabilities
- Publicly acknowledge researchers (with permission)

### Terms and Conditions

1. Rewards are at the sole discretion of the Co-Ownership Marketplace team
2. Duplicate submissions will not be rewarded
3. Rewards are paid in USDC on Solana
4. Researchers must provide KYC information for rewards >$10,000
5. Researchers must sign a non-disclosure agreement
6. All intellectual property rights belong to Co-Ownership Marketplace

## Hall of Fame

We publicly acknowledge security researchers who have helped us (with their permission):

| Researcher | Vulnerability | Severity | Date |
|------------|---------------|----------|------|
| [To be populated] | | | |

## Program Updates

**Version 1.0** - January 2026
- Initial program launch
- Scope: Smart contracts, backend, frontend
- Maximum reward: $500,000

## FAQ

### Q: Can I test on production?
**A**: Only read-only testing. No active exploitation or data modification.

### Q: How long until I get paid?
**A**: Within 14 days of fix deployment and verification.

### Q: What if my vulnerability is a duplicate?
**A**: Only the first reporter receives the reward. We'll notify you if it's a duplicate.

### Q: Can I disclose the vulnerability publicly?
**A**: Only after we've fixed it and given you permission. Typically 90 days after fix.

### Q: Do you accept anonymous submissions?
**A**: Yes, but KYC is required for rewards >$10,000.

### Q: What payment methods do you support?
**A**: USDC on Solana. Other cryptocurrencies may be considered.

### Q: Can I submit multiple vulnerabilities?
**A**: Yes! Each unique vulnerability is eligible for a reward.

### Q: What if I disagree with the severity assessment?
**A**: We're open to discussion. Provide additional context and we'll review.

## Resources

- **Documentation**: https://docs.co-ownership-marketplace.com
- **GitHub**: https://github.com/co-ownership-marketplace
- **Audit Reports**: https://docs.co-ownership-marketplace.com/audits
- **Security Best Practices**: https://docs.co-ownership-marketplace.com/security

## Acknowledgments

We thank the security research community for helping us build a safer platform. Your contributions are invaluable to protecting our users.

---

**Last Updated**: January 30, 2026  
**Program Manager**: security@co-ownership-marketplace.com
