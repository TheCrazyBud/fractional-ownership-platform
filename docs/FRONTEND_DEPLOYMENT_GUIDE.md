# Frontend Deployment Guide

## Overview

This guide covers deploying the Next.js frontend application for the Universal Co-Ownership Marketplace Platform. The frontend can be deployed to either Vercel (recommended for Next.js) or AWS CloudFront/S3 for full control.

## Prerequisites

- Node.js 18+ installed
- npm or yarn package manager
- Access to deployment platform (Vercel or AWS)
- Domain name (optional but recommended)
- SSL certificate (handled automatically by Vercel, manual for AWS)

## Deployment Options

### Option 1: Vercel Deployment (Recommended)

Vercel is the recommended platform for Next.js applications, offering:
- Zero-configuration deployment
- Automatic SSL certificates
- Global CDN
- Automatic preview deployments
- Built-in analytics
- Edge functions support

#### Step 1: Prepare Environment Variables

Create a `.env.production` file in the `frontend/` directory:

```bash
# API Configuration
NEXT_PUBLIC_API_URL=https://api.yourdomain.com
NEXT_PUBLIC_WS_URL=wss://api.yourdomain.com

# Blockchain Configuration
NEXT_PUBLIC_SOLANA_RPC_URL=https://api.mainnet-beta.solana.com
NEXT_PUBLIC_SOLANA_NETWORK=mainnet-beta

# Program IDs (from Solana deployment)
NEXT_PUBLIC_OWNERSHIP_TOKEN_PROGRAM_ID=YourOwnershipTokenProgramId
NEXT_PUBLIC_ESCROW_PROGRAM_ID=YourEscrowProgramId
NEXT_PUBLIC_GOVERNANCE_PROGRAM_ID=YourGovernanceProgramId
NEXT_PUBLIC_MULTISIG_PROGRAM_ID=YourMultisigProgramId

# KYC Integration
NEXT_PUBLIC_SUMSUB_APP_TOKEN=your_sumsub_app_token
NEXT_PUBLIC_SUMSUB_FLOW_NAME=your_kyc_flow_name

# Analytics (optional)
NEXT_PUBLIC_GA_TRACKING_ID=your_google_analytics_id
NEXT_PUBLIC_SENTRY_DSN=your_sentry_dsn

# Feature Flags
NEXT_PUBLIC_ENABLE_BITCOIN_PAYMENTS=true
NEXT_PUBLIC_ENABLE_ETHEREUM_PAYMENTS=true
NEXT_PUBLIC_ENABLE_GOVERNANCE=true
```

#### Step 2: Install Vercel CLI

```bash
npm install -g vercel
```

#### Step 3: Login to Vercel

```bash
vercel login
```

#### Step 4: Deploy to Vercel

From the `frontend/` directory:

```bash
# Deploy to preview environment
vercel

# Deploy to production
vercel --prod
```

#### Step 5: Configure Environment Variables in Vercel Dashboard

1. Go to https://vercel.com/dashboard
2. Select your project
3. Navigate to Settings > Environment Variables
4. Add all variables from `.env.production`
5. Set appropriate environments (Production, Preview, Development)

#### Step 6: Configure Custom Domain (Optional)

1. In Vercel Dashboard, go to Settings > Domains
2. Add your custom domain (e.g., `app.yourdomain.com`)
3. Configure DNS records as instructed by Vercel
4. SSL certificate will be provisioned automatically

#### Step 7: Configure Build Settings

In Vercel Dashboard, go to Settings > General:

- **Framework Preset**: Next.js
- **Build Command**: `npm run build` or `yarn build`
- **Output Directory**: `.next`
- **Install Command**: `npm install` or `yarn install`
- **Node.js Version**: 18.x

#### Step 8: Enable Analytics and Monitoring

1. In Vercel Dashboard, enable Vercel Analytics
2. Configure Sentry for error tracking
3. Set up uptime monitoring

### Option 2: AWS CloudFront + S3 Deployment

For organizations requiring full infrastructure control, deploy to AWS.

#### Step 1: Build Production Bundle

```bash
cd frontend
npm run build
npm run export  # For static export
```

This creates an `out/` directory with static files.

#### Step 2: Create S3 Bucket

```bash
aws s3 mb s3://your-frontend-bucket-name --region us-east-1
```

#### Step 3: Configure S3 Bucket for Static Website Hosting

```bash
aws s3 website s3://your-frontend-bucket-name \
  --index-document index.html \
  --error-document 404.html
```

#### Step 4: Set Bucket Policy

Create `bucket-policy.json`:

```json
{
  "Version": "2012-10-17",
  "Statement": [
    {
      "Sid": "PublicReadGetObject",
      "Effect": "Allow",
      "Principal": "*",
      "Action": "s3:GetObject",
      "Resource": "arn:aws:s3:::your-frontend-bucket-name/*"
    }
  ]
}
```

Apply policy:

```bash
aws s3api put-bucket-policy \
  --bucket your-frontend-bucket-name \
  --policy file://bucket-policy.json
```

#### Step 5: Upload Files to S3

```bash
aws s3 sync out/ s3://your-frontend-bucket-name \
  --delete \
  --cache-control "public, max-age=31536000, immutable" \
  --exclude "*.html" \
  --exclude "service-worker.js"

# Upload HTML files with shorter cache
aws s3 sync out/ s3://your-frontend-bucket-name \
  --delete \
  --cache-control "public, max-age=0, must-revalidate" \
  --exclude "*" \
  --include "*.html" \
  --include "service-worker.js"
```

#### Step 6: Create CloudFront Distribution

Create `cloudfront-config.json`:

```json
{
  "CallerReference": "frontend-deployment-2026",
  "Comment": "Co-Ownership Marketplace Frontend",
  "Enabled": true,
  "Origins": {
    "Quantity": 1,
    "Items": [
      {
        "Id": "S3-your-frontend-bucket-name",
        "DomainName": "your-frontend-bucket-name.s3.amazonaws.com",
        "S3OriginConfig": {
          "OriginAccessIdentity": ""
        }
      }
    ]
  },
  "DefaultRootObject": "index.html",
  "DefaultCacheBehavior": {
    "TargetOriginId": "S3-your-frontend-bucket-name",
    "ViewerProtocolPolicy": "redirect-to-https",
    "AllowedMethods": {
      "Quantity": 2,
      "Items": ["GET", "HEAD"]
    },
    "Compress": true,
    "ForwardedValues": {
      "QueryString": false,
      "Cookies": {
        "Forward": "none"
      }
    },
    "MinTTL": 0,
    "DefaultTTL": 86400,
    "MaxTTL": 31536000
  },
  "CustomErrorResponses": {
    "Quantity": 1,
    "Items": [
      {
        "ErrorCode": 404,
        "ResponsePagePath": "/404.html",
        "ResponseCode": "404",
        "ErrorCachingMinTTL": 300
      }
    ]
  },
  "PriceClass": "PriceClass_All"
}
```

Create distribution:

```bash
aws cloudfront create-distribution --distribution-config file://cloudfront-config.json
```

#### Step 7: Configure SSL Certificate

1. Request certificate in AWS Certificate Manager (ACM):

```bash
aws acm request-certificate \
  --domain-name app.yourdomain.com \
  --validation-method DNS \
  --region us-east-1
```

2. Validate domain ownership via DNS
3. Attach certificate to CloudFront distribution

#### Step 8: Configure Custom Domain

1. Update CloudFront distribution with custom domain
2. Create Route 53 DNS record pointing to CloudFront distribution
3. Wait for DNS propagation (up to 48 hours)

## Environment-Specific Configuration

### Development Environment

```bash
NEXT_PUBLIC_API_URL=http://localhost:8080
NEXT_PUBLIC_SOLANA_NETWORK=devnet
```

### Staging Environment

```bash
NEXT_PUBLIC_API_URL=https://api-staging.yourdomain.com
NEXT_PUBLIC_SOLANA_NETWORK=devnet
```

### Production Environment

```bash
NEXT_PUBLIC_API_URL=https://api.yourdomain.com
NEXT_PUBLIC_SOLANA_NETWORK=mainnet-beta
```

## CI/CD Pipeline

### GitHub Actions Workflow

Create `.github/workflows/deploy-frontend.yml`:

```yaml
name: Deploy Frontend

on:
  push:
    branches:
      - main
    paths:
      - 'frontend/**'

jobs:
  deploy:
    runs-on: ubuntu-latest
    
    steps:
      - name: Checkout code
        uses: actions/checkout@v3
      
      - name: Setup Node.js
        uses: actions/setup-node@v3
        with:
          node-version: '18'
          cache: 'npm'
          cache-dependency-path: frontend/package-lock.json
      
      - name: Install dependencies
        working-directory: frontend
        run: npm ci
      
      - name: Run tests
        working-directory: frontend
        run: npm test
      
      - name: Build application
        working-directory: frontend
        run: npm run build
        env:
          NEXT_PUBLIC_API_URL: ${{ secrets.NEXT_PUBLIC_API_URL }}
          NEXT_PUBLIC_SOLANA_RPC_URL: ${{ secrets.NEXT_PUBLIC_SOLANA_RPC_URL }}
          NEXT_PUBLIC_OWNERSHIP_TOKEN_PROGRAM_ID: ${{ secrets.NEXT_PUBLIC_OWNERSHIP_TOKEN_PROGRAM_ID }}
      
      - name: Deploy to Vercel
        uses: amondnet/vercel-action@v20
        with:
          vercel-token: ${{ secrets.VERCEL_TOKEN }}
          vercel-org-id: ${{ secrets.VERCEL_ORG_ID }}
          vercel-project-id: ${{ secrets.VERCEL_PROJECT_ID }}
          vercel-args: '--prod'
          working-directory: frontend
```

## Performance Optimization

### 1. Enable Compression

Vercel enables compression automatically. For AWS:

```bash
# Enable gzip compression in CloudFront
aws cloudfront update-distribution \
  --id YOUR_DISTRIBUTION_ID \
  --distribution-config file://cloudfront-config-with-compression.json
```

### 2. Configure Caching

- Static assets (JS, CSS, images): 1 year cache
- HTML files: No cache (always revalidate)
- API responses: No cache

### 3. Enable HTTP/2

Both Vercel and CloudFront support HTTP/2 by default.

### 4. Image Optimization

Next.js Image component automatically optimizes images. Ensure proper configuration:

```javascript
// next.config.js
module.exports = {
  images: {
    domains: ['your-api-domain.com', 'ipfs.io'],
    formats: ['image/avif', 'image/webp'],
  },
}
```

## Security Configuration

### 1. Content Security Policy

Add to `next.config.js`:

```javascript
const securityHeaders = [
  {
    key: 'Content-Security-Policy',
    value: `
      default-src 'self';
      script-src 'self' 'unsafe-eval' 'unsafe-inline' https://cdn.vercel-insights.com;
      style-src 'self' 'unsafe-inline';
      img-src 'self' data: https:;
      font-src 'self' data:;
      connect-src 'self' https://api.yourdomain.com wss://api.yourdomain.com https://api.mainnet-beta.solana.com;
      frame-ancestors 'none';
    `.replace(/\s{2,}/g, ' ').trim()
  },
  {
    key: 'X-Frame-Options',
    value: 'DENY'
  },
  {
    key: 'X-Content-Type-Options',
    value: 'nosniff'
  },
  {
    key: 'Referrer-Policy',
    value: 'strict-origin-when-cross-origin'
  },
  {
    key: 'Permissions-Policy',
    value: 'camera=(), microphone=(), geolocation=()'
  }
]

module.exports = {
  async headers() {
    return [
      {
        source: '/:path*',
        headers: securityHeaders,
      },
    ]
  },
}
```

### 2. Environment Variable Security

- Never commit `.env` files to version control
- Use platform-specific secret management (Vercel Secrets, AWS Secrets Manager)
- Rotate API keys regularly
- Use different keys for each environment

### 3. CORS Configuration

Ensure backend API allows requests from frontend domain:

```rust
// backend/src/main.rs
use actix_cors::Cors;

let cors = Cors::default()
    .allowed_origin("https://app.yourdomain.com")
    .allowed_methods(vec!["GET", "POST", "PUT", "DELETE"])
    .allowed_headers(vec![header::AUTHORIZATION, header::CONTENT_TYPE])
    .max_age(3600);
```

## Monitoring and Analytics

### 1. Vercel Analytics

Enable in Vercel Dashboard for:
- Page view tracking
- Performance metrics
- User demographics

### 2. Sentry Error Tracking

```bash
npm install @sentry/nextjs
```

Configure `sentry.client.config.js`:

```javascript
import * as Sentry from '@sentry/nextjs';

Sentry.init({
  dsn: process.env.NEXT_PUBLIC_SENTRY_DSN,
  environment: process.env.NODE_ENV,
  tracesSampleRate: 0.1,
});
```

### 3. Google Analytics

```javascript
// lib/gtag.js
export const GA_TRACKING_ID = process.env.NEXT_PUBLIC_GA_TRACKING_ID;

export const pageview = (url) => {
  window.gtag('config', GA_TRACKING_ID, {
    page_path: url,
  });
};
```

### 4. Custom Metrics

Track key business metrics:
- Asset views
- Purchase conversions
- Wallet connections
- KYC completion rate
- Governance participation

## Rollback Procedures

### Vercel Rollback

1. Go to Vercel Dashboard > Deployments
2. Find previous successful deployment
3. Click "Promote to Production"

### AWS Rollback

1. Keep previous S3 deployment in separate prefix
2. Update CloudFront origin to point to previous version
3. Invalidate CloudFront cache

```bash
aws cloudfront create-invalidation \
  --distribution-id YOUR_DISTRIBUTION_ID \
  --paths "/*"
```

## Health Checks

### Frontend Health Endpoint

Create `pages/api/health.ts`:

```typescript
import type { NextApiRequest, NextApiResponse } from 'next';

export default function handler(
  req: NextApiRequest,
  res: NextApiResponse
) {
  res.status(200).json({
    status: 'healthy',
    timestamp: new Date().toISOString(),
    version: process.env.NEXT_PUBLIC_APP_VERSION || '1.0.0',
  });
}
```

### Uptime Monitoring

Configure monitoring services:
- UptimeRobot
- Pingdom
- AWS CloudWatch (for AWS deployment)

## Cost Estimation

### Vercel Costs

- **Hobby Plan**: Free (personal projects)
- **Pro Plan**: $20/month per user
  - Unlimited bandwidth
  - Advanced analytics
  - Team collaboration
- **Enterprise**: Custom pricing

### AWS Costs (Estimated Monthly)

- **S3 Storage**: $0.023/GB (~$2 for 100GB)
- **CloudFront**: $0.085/GB for first 10TB (~$85 for 1TB transfer)
- **Route 53**: $0.50 per hosted zone
- **ACM Certificate**: Free
- **Total**: ~$90-150/month for moderate traffic

## Troubleshooting

### Build Failures

```bash
# Clear Next.js cache
rm -rf .next

# Clear node_modules
rm -rf node_modules
npm install

# Check for TypeScript errors
npm run type-check
```

### Environment Variable Issues

```bash
# Verify environment variables are loaded
console.log(process.env.NEXT_PUBLIC_API_URL);

# Check build-time vs runtime variables
# NEXT_PUBLIC_* variables are embedded at build time
```

### Wallet Connection Issues

- Verify Solana RPC URL is accessible
- Check CORS configuration
- Ensure wallet adapter is properly configured
- Test with different wallet providers

### API Connection Issues

- Verify API URL is correct
- Check CORS headers
- Ensure SSL certificates are valid
- Test API endpoints directly

## Post-Deployment Checklist

- [ ] Verify all pages load correctly
- [ ] Test wallet connection with multiple providers
- [ ] Complete a test asset purchase flow
- [ ] Verify KYC integration works
- [ ] Test governance voting
- [ ] Check secondary market functionality
- [ ] Verify portfolio dashboard displays correctly
- [ ] Test on multiple browsers (Chrome, Firefox, Safari, Edge)
- [ ] Test on mobile devices
- [ ] Verify SSL certificate is valid
- [ ] Check all environment variables are set
- [ ] Verify analytics tracking works
- [ ] Test error tracking with Sentry
- [ ] Confirm CDN caching is working
- [ ] Run Lighthouse performance audit (target: 90+ score)
- [ ] Verify SEO meta tags are correct
- [ ] Test social media sharing previews

## Maintenance

### Regular Updates

- Update dependencies monthly: `npm update`
- Security patches: `npm audit fix`
- Next.js version updates: Follow migration guides
- Monitor Vercel/AWS service announcements

### Performance Monitoring

- Review Vercel Analytics weekly
- Check Core Web Vitals scores
- Monitor error rates in Sentry
- Review API response times

### Security Audits

- Quarterly security reviews
- Dependency vulnerability scans
- Penetration testing annually
- Review access logs for suspicious activity

## Support and Resources

- **Next.js Documentation**: https://nextjs.org/docs
- **Vercel Documentation**: https://vercel.com/docs
- **AWS CloudFront Documentation**: https://docs.aws.amazon.com/cloudfront/
- **Solana Web3.js**: https://solana-labs.github.io/solana-web3.js/
- **Wallet Adapter**: https://github.com/solana-labs/wallet-adapter

## Conclusion

This deployment guide provides comprehensive instructions for deploying the frontend application to production. Choose Vercel for simplicity and Next.js optimization, or AWS for full infrastructure control. Follow security best practices, monitor performance, and maintain regular updates for a reliable production deployment.
