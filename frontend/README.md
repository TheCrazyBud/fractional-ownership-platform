# Co-Ownership Marketplace Frontend

This is the frontend application for the Universal Co-Ownership Marketplace Platform, built with Next.js 15, React 19, and TypeScript.

## Features

- **Asset Discovery**: Browse and search fractional ownership opportunities
- **Multi-Chain Payments**: Support for BTC, ETH, SOL, and stablecoins
- **Portfolio Management**: Track your investments and performance
- **Governance**: Participate in asset-level decision making
- **Secondary Market**: Trade ownership fractions with other users
- **Wallet Integration**: Connect with Solana wallets (Phantom, Solflare, etc.)

## Tech Stack

- **Framework**: Next.js 15 (App Router)
- **UI**: React 19, Tailwind CSS 4
- **Language**: TypeScript
- **State Management**: React Context (to be added)
- **Blockchain**: Solana Web3.js, Wallet Adapter (to be added)
- **API Client**: Fetch API with custom wrapper

## Getting Started

### Prerequisites

- Node.js 18+ and npm
- A Solana wallet (Phantom, Solflare, etc.)

### Installation

1. Install dependencies:
```bash
npm install
```

2. Copy the environment variables:
```bash
cp .env.example .env.local
```

3. Update `.env.local` with your configuration:
```env
NEXT_PUBLIC_API_URL=http://localhost:8080/api
NEXT_PUBLIC_SOLANA_NETWORK=devnet
NEXT_PUBLIC_SOLANA_RPC_URL=https://api.devnet.solana.com
```

### Development

Run the development server:

```bash
npm run dev
```

Open [http://localhost:3000](http://localhost:3000) in your browser.

### Build

Build for production:

```bash
npm run build
```

Start the production server:

```bash
npm start
```

## Project Structure

```
frontend/
├── app/                    # Next.js app router pages
│   ├── assets/            # Asset discovery and detail pages
│   ├── portfolio/         # User portfolio page
│   ├── governance/        # Governance and voting page
│   ├── market/            # Secondary market page
│   ├── profile/           # User profile and settings
│   ├── layout.tsx         # Root layout with navigation
│   └── page.tsx           # Home/landing page
├── components/            # Reusable React components
│   ├── Navigation.tsx     # Main navigation bar
│   └── Footer.tsx         # Footer component
├── lib/                   # Utility functions and configurations
│   ├── api.ts            # API client functions
│   ├── types.ts          # TypeScript type definitions
│   └── utils.ts          # Helper functions
├── public/               # Static assets
└── .env.local           # Environment variables (not in git)
```

## Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `NEXT_PUBLIC_API_URL` | Backend API URL | `http://localhost:8080/api` |
| `NEXT_PUBLIC_WS_URL` | WebSocket URL | `ws://localhost:8080/ws` |
| `NEXT_PUBLIC_SOLANA_NETWORK` | Solana network (devnet/mainnet) | `devnet` |
| `NEXT_PUBLIC_SOLANA_RPC_URL` | Solana RPC endpoint | `https://api.devnet.solana.com` |

## Next Steps

The following features need to be implemented:

1. **Wallet Integration** (Task 18.2)
   - Integrate Solana Wallet Adapter
   - Implement wallet connection and authentication
   - Add wallet signature verification

2. **KYC Flow** (Task 18.3)
   - Integrate Sumsub KYC widget
   - Handle KYC status updates
   - Display verification requirements

3. **Asset Pages** (Tasks 18.4-18.5)
   - Implement asset listing with filters
   - Create detailed asset view
   - Add purchase flow

4. **Purchase Flow** (Task 18.6)
   - Multi-chain payment selection
   - Payment address generation
   - Payment monitoring and confirmation

5. **Portfolio Dashboard** (Task 18.7)
   - Display owned assets
   - Show performance metrics
   - Revenue tracking

6. **Governance Interface** (Task 18.8)
   - Proposal listing and details
   - Voting interface
   - Results display

7. **Secondary Market** (Task 18.9)
   - Order book display
   - Create sell orders
   - Buy order fulfillment

## Contributing

Please follow the existing code style and patterns. All components should be:
- Typed with TypeScript
- Responsive (mobile-first)
- Accessible (WCAG 2.1 AA)
- Well-documented

## License

Proprietary - All rights reserved
