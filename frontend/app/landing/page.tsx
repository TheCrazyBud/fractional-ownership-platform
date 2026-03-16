import { Metadata } from 'next';
import HeroSection from '@/components/landing/HeroSection';
import FeaturesShowcase from '@/components/landing/FeaturesShowcase';
import HowItWorks from '@/components/landing/HowItWorks';
import AssetCategories from '@/components/landing/AssetCategories';
import TrustIndicators from '@/components/landing/TrustIndicators';
import FAQSection from '@/components/landing/FAQSection';
import WaitlistCTA from '@/components/landing/WaitlistCTA';

export const metadata: Metadata = {
  title: 'Universal Co-Ownership Marketplace | Fractional Asset Ownership',
  description: 'Invest in luxury assets through blockchain-powered fractional ownership. Buy, sell, and govern real-world assets with crypto. Join the waitlist for early access.',
  keywords: [
    'fractional ownership',
    'blockchain',
    'real estate investment',
    'luxury assets',
    'tokenized assets',
    'crypto investment',
    'DeFi',
    'asset tokenization',
    'co-ownership',
    'Solana',
  ],
  openGraph: {
    title: 'Universal Co-Ownership Marketplace | Fractional Asset Ownership',
    description: 'Invest in luxury assets through blockchain-powered fractional ownership. Join the waitlist for early access.',
    type: 'website',
    url: 'https://coownership.com/landing',
    images: [
      {
        url: '/og-image.jpg',
        width: 1200,
        height: 630,
        alt: 'Universal Co-Ownership Marketplace',
      },
    ],
  },
  twitter: {
    card: 'summary_large_image',
    title: 'Universal Co-Ownership Marketplace | Fractional Asset Ownership',
    description: 'Invest in luxury assets through blockchain-powered fractional ownership.',
    images: ['/og-image.jpg'],
  },
  alternates: {
    canonical: 'https://coownership.com/landing',
  },
};

export default function LandingPage() {
  return (
    <main className="landing-page min-h-screen bg-gradient-to-b from-gray-50 to-white">
      {/* Hero Section */}
      <HeroSection
        headline="Own a Piece of Luxury"
        subheadline="Invest in high-value assets through blockchain-powered fractional ownership. From yachts to real estate, start building your portfolio today."
        ctaPrimary={{
          text: 'Join Waitlist',
          href: '#waitlist',
          variant: 'primary',
        }}
        ctaSecondary={{
          text: 'Learn More',
          href: '#features',
          variant: 'outline',
        }}
        stats={{
          totalAssets: 150,
          totalValue: '$500M+',
          activeInvestors: 5000,
        }}
      />

      {/* Features Showcase */}
      <section id="features" className="py-20">
        <FeaturesShowcase
          features={[
            {
              id: 'fractional-ownership',
              icon: 'PieChart',
              title: 'Fractional Ownership',
              description: 'Own a fraction of high-value assets starting from as little as $100',
              benefits: [
                'Low entry barriers',
                'Diversified portfolio',
                'Blockchain-verified ownership',
              ],
            },
            {
              id: 'multi-chain-payments',
              icon: 'Coins',
              title: 'Multi-Chain Payments',
              description: 'Pay with BTC, ETH, SOL, or stablecoins across multiple blockchains',
              benefits: [
                'Flexible payment options',
                'Instant settlement',
                'Low transaction fees',
              ],
            },
            {
              id: 'governance-rights',
              icon: 'Vote',
              title: 'Governance Rights',
              description: 'Vote on asset decisions proportional to your ownership stake',
              benefits: [
                'Democratic decision-making',
                'Transparent voting',
                'On-chain governance',
              ],
            },
            {
              id: 'revenue-sharing',
              icon: 'TrendingUp',
              title: 'Revenue Distribution',
              description: 'Earn passive income from asset usage and appreciation',
              benefits: [
                'Automatic distributions',
                'Transparent accounting',
                'Monthly payouts',
              ],
            },
            {
              id: 'secondary-market',
              icon: 'ArrowLeftRight',
              title: 'Secondary Market',
              description: 'Trade your ownership fractions anytime on our secure marketplace',
              benefits: [
                'Instant liquidity',
                'Fair market pricing',
                'Escrow protection',
              ],
            },
            {
              id: 'enterprise-security',
              icon: 'Shield',
              title: 'Enterprise Security',
              description: 'Bank-grade KYC/AML compliance and multi-signature security',
              benefits: [
                'Regulatory compliant',
                'Fraud prevention',
                '24/7 monitoring',
              ],
            },
          ]}
          layout="grid"
          columns={3}
        />
      </section>

      {/* How It Works */}
      <section id="how-it-works" className="py-20 bg-gray-50">
        <HowItWorks
          steps={[
            {
              step: 1,
              title: 'Create Account & Verify',
              description: 'Sign up with your wallet and complete KYC verification in minutes',
              icon: 'UserCheck',
            },
            {
              step: 2,
              title: 'Browse & Invest',
              description: 'Explore curated assets and purchase fractions with crypto',
              icon: 'Search',
            },
            {
              step: 3,
              title: 'Earn & Govern',
              description: 'Receive revenue distributions and vote on asset decisions',
              icon: 'Coins',
            },
            {
              step: 4,
              title: 'Trade Anytime',
              description: 'Sell your fractions on the secondary market whenever you want',
              icon: 'ArrowLeftRight',
            },
          ]}
          layout="horizontal"
        />
      </section>

      {/* Asset Categories */}
      <section id="assets" className="py-20">
        <AssetCategories
          categories={[
            {
              id: 'real-estate',
              name: 'Commercial Real Estate',
              description: 'Prime office buildings, retail spaces, and mixed-use developments',
              image: '/assets/real-estate.jpg',
              exampleAssets: ['Manhattan Office Tower', 'Miami Retail Center', 'Austin Tech Campus'],
              minInvestment: '$100',
              expectedReturn: '8-12% APY',
            },
            {
              id: 'luxury-yachts',
              name: 'Luxury Yachts',
              description: 'High-end yachts available for co-ownership and charter revenue',
              image: '/assets/yacht.jpg',
              exampleAssets: ['Mediterranean Dream', 'Caribbean Explorer', 'Pacific Voyager'],
              minInvestment: '$500',
              expectedReturn: '10-15% APY',
            },
            {
              id: 'private-jets',
              name: 'Private Jets',
              description: 'Fractional ownership of business jets with charter income',
              image: '/assets/jet.jpg',
              exampleAssets: ['Gulfstream G650', 'Bombardier Global 7500', 'Cessna Citation X'],
              minInvestment: '$1,000',
              expectedReturn: '12-18% APY',
            },
            {
              id: 'art-collectibles',
              name: 'Art & Collectibles',
              description: 'Blue-chip artwork and rare collectibles with appreciation potential',
              image: '/assets/art.jpg',
              exampleAssets: ['Contemporary Masters', 'Vintage Watches', 'Rare Automobiles'],
              minInvestment: '$250',
              expectedReturn: '15-25% APY',
            },
          ]}
        />
      </section>

      {/* Trust Indicators */}
      <section id="trust" className="py-20 bg-gray-50">
        <TrustIndicators
          indicators={[
            {
              type: 'security',
              content: {
                name: 'SOC 2 Type II Certified',
                logo: '/badges/soc2.svg',
                description: 'Enterprise-grade security standards',
              },
            },
            {
              type: 'compliance',
              content: {
                name: 'SEC Registered',
                logo: '/badges/sec.svg',
                description: 'Fully compliant with securities regulations',
              },
            },
            {
              type: 'testimonial',
              content: {
                quote: 'Finally, a platform that makes luxury asset investment accessible. The governance features are game-changing.',
                author: 'Sarah Chen',
                role: 'Angel Investor',
                rating: 5,
              },
            },
            {
              type: 'testimonial',
              content: {
                quote: 'The multi-chain payment support and instant settlement make this the future of asset ownership.',
                author: 'Michael Rodriguez',
                role: 'Crypto Fund Manager',
                rating: 5,
              },
            },
            {
              type: 'testimonial',
              content: {
                quote: 'Transparent, secure, and incredibly easy to use. I\'ve diversified my portfolio across 5 assets already.',
                author: 'Emily Thompson',
                role: 'Real Estate Investor',
                rating: 5,
              },
            },
          ]}
        />
      </section>

      {/* Waitlist CTA - Inline */}
      <section id="waitlist" className="py-20">
        <WaitlistCTA variant="inline" position="middle" />
      </section>

      {/* FAQ Section */}
      <section id="faq" className="py-20 bg-gray-50">
        <FAQSection
          items={[
            {
              id: 'what-is-fractional-ownership',
              question: 'What is fractional ownership?',
              answer: 'Fractional ownership allows multiple investors to own shares of a high-value asset. Each owner holds a percentage of the asset, represented by blockchain tokens, and receives proportional benefits including revenue distributions and governance rights.',
              category: 'general',
            },
            {
              id: 'how-to-start',
              question: 'How do I get started?',
              answer: 'Simply create an account, complete KYC verification, and connect your crypto wallet. You can then browse available assets and purchase fractions using BTC, ETH, SOL, or stablecoins.',
              category: 'general',
            },
            {
              id: 'minimum-investment',
              question: 'What is the minimum investment?',
              answer: 'Minimum investments vary by asset type, starting from as low as $100 for some real estate opportunities. Each asset listing shows its specific minimum investment requirement.',
              category: 'investment',
            },
            {
              id: 'how-earn-money',
              question: 'How do I earn money from my investments?',
              answer: 'You earn through two ways: (1) Revenue distributions from asset usage (rentals, charters, etc.) paid monthly, and (2) Capital appreciation when you sell your fractions on the secondary market.',
              category: 'investment',
            },
            {
              id: 'security-measures',
              question: 'How secure is the platform?',
              answer: 'We employ bank-grade security including multi-signature wallets, SOC 2 Type II certification, comprehensive KYC/AML compliance, real-time fraud detection, and 24/7 security monitoring.',
              category: 'security',
            },
            {
              id: 'kyc-required',
              question: 'Is KYC verification required?',
              answer: 'Yes, all users must complete KYC verification to comply with securities regulations. The process takes 5-10 minutes and includes identity verification and accredited investor status confirmation where applicable.',
              category: 'security',
            },
            {
              id: 'supported-cryptocurrencies',
              question: 'What cryptocurrencies are supported?',
              answer: 'We support Bitcoin (BTC), Ethereum (ETH), Solana (SOL), USDC, USDT, and other major stablecoins. All payments are processed on-chain with instant settlement.',
              category: 'technical',
            },
            {
              id: 'sell-fractions',
              question: 'Can I sell my fractions anytime?',
              answer: 'Yes, you can list your fractions for sale on our secondary market anytime. Orders are matched automatically, and trades settle instantly with escrow protection.',
              category: 'investment',
            },
          ]}
          expandable={true}
        />
      </section>

      {/* Bottom Waitlist Banner */}
      <WaitlistCTA variant="banner" position="bottom" />

      {/* Structured Data for SEO */}
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{
          __html: JSON.stringify({
            '@context': 'https://schema.org',
            '@type': 'Organization',
            name: 'Universal Co-Ownership Marketplace',
            description: 'Blockchain-powered fractional ownership platform for luxury assets',
            url: 'https://coownership.com',
            logo: 'https://coownership.com/logo.png',
            sameAs: [
              'https://twitter.com/coownership',
              'https://linkedin.com/company/coownership',
            ],
          }),
        }}
      />
    </main>
  );
}
