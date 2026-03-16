# Design Document: Landing Page with Waitlist Integration

## Overview

This design document outlines the implementation of an informative, conversion-optimized landing page with integrated waitlist functionality for the Universal Co-Ownership Marketplace Platform. The landing page serves as the primary entry point for new users, communicating the platform's value proposition, showcasing key features, building trust through social proof and credibility indicators, and capturing early user interest through a waitlist system. The design emphasizes visual appeal, clear messaging, and seamless user experience to maximize conversion rates while maintaining the platform's professional blockchain-based marketplace identity.

## Architecture

The landing page follows a modern Next.js 15 App Router architecture with server-side rendering for optimal SEO and performance, client-side interactivity for dynamic components, and API integration for waitlist management.

```mermaid
graph TD
    A[Landing Page Route] --> B[Hero Section]
    A --> C[Value Proposition]
    A --> D[Features Showcase]
    A --> E[How It Works]
    A --> F[Asset Categories]
    A --> G[Trust Indicators]
    A --> H[Waitlist CTA]
    
    H --> I[Waitlist Form Component]
    I --> J[Client-Side Validation]
    J --> K[API Route Handler]
    K --> L[Backend API]
    L --> M[PostgreSQL Database]
    L --> N[Email Service]
    
    B --> O[Animated Hero]
    D --> P[Feature Cards]
    F --> Q[Category Grid]
    G --> R[Social Proof]
    G --> S[Security Badges]
```

## Sequence Diagrams

### Waitlist Signup Flow

```mermaid
sequenceDiagram
    participant U as User
    participant LP as Landing Page
    participant F as Waitlist Form
    participant API as API Route
    participant B as Backend Service
    participant DB as PostgreSQL
    participant E as Email Service
    
    U->>LP: Scrolls to Waitlist CTA
    U->>F: Clicks "Join Waitlist"
    F->>F: Opens Modal/Form
    U->>F: Enters email, name, interest
    F->>F: Client-side validation
    F->>API: POST /api/waitlist
    API->>API: Validate input
    API->>B: POST /api/waitlist/register
    B->>DB: Check if email exists
    alt Email already registered
        DB-->>B: Email found
        B-->>API: 409 Conflict
        API-->>F: Already registered
        F-->>U: Show "Already on waitlist"
    else New registration
        DB-->>B: Email not found
        B->>DB: INSERT waitlist entry
        DB-->>B: Success
        B->>E: Send confirmation email
        E-->>B: Email sent
        B-->>API: 201 Created
        API-->>F: Success response
        F-->>U: Show success message
        F->>F: Close modal
        LP->>LP: Show thank you banner
    end
```

### Page Load and Analytics Flow

```mermaid
sequenceDiagram
    participant U as User
    participant B as Browser
    participant LP as Landing Page
    participant A as Analytics
    participant CDN as CDN/Assets
    
    U->>B: Navigates to landing page
    B->>LP: Request page
    LP->>LP: Server-side render
    LP->>CDN: Load images/assets
    CDN-->>LP: Assets delivered
    LP-->>B: HTML + hydration data
    B->>B: Hydrate React components
    B->>A: Track page view
    U->>LP: Scrolls page
    LP->>A: Track scroll depth
    U->>LP: Clicks feature card
    LP->>A: Track engagement
    U->>LP: Clicks CTA button
    LP->>A: Track conversion intent
```

## Components and Interfaces

### Component 1: LandingPage (Server Component)

**Purpose**: Main landing page container that orchestrates all sections and provides SEO metadata

**Interface**:
```typescript
// app/landing/page.tsx
export default async function LandingPage(): Promise<JSX.Element>

// Metadata for SEO
export const metadata: Metadata = {
  title: string
  description: string
  keywords: string[]
  openGraph: OpenGraphMetadata
}
```

**Responsibilities**:
- Server-side render all static content
- Provide SEO metadata and structured data
- Orchestrate section components
- Handle initial page load performance


### Component 2: HeroSection (Server Component)

**Purpose**: Above-the-fold hero section with compelling headline, value proposition, and primary CTA

**Interface**:
```typescript
interface HeroSectionProps {
  headline: string
  subheadline: string
  ctaPrimary: CTAButton
  ctaSecondary?: CTAButton
  backgroundImage?: string
  stats?: PlatformStats
}

interface CTAButton {
  text: string
  href: string
  variant: 'primary' | 'secondary' | 'outline'
  onClick?: () => void
}

interface PlatformStats {
  totalAssets: number
  totalValue: string
  activeInvestors: number
}

export function HeroSection(props: HeroSectionProps): JSX.Element
```

**Responsibilities**:
- Display compelling headline and value proposition
- Render primary and secondary CTAs
- Show platform statistics for social proof
- Implement responsive design for mobile/desktop
- Optimize for Core Web Vitals (LCP)


### Component 3: FeaturesShowcase (Server Component)

**Purpose**: Highlight key platform features with icons, descriptions, and benefits

**Interface**:
```typescript
interface Feature {
  id: string
  icon: IconType
  title: string
  description: string
  benefits: string[]
  learnMoreUrl?: string
}

interface FeaturesShowcaseProps {
  features: Feature[]
  layout: 'grid' | 'carousel' | 'tabs'
  columns?: 2 | 3 | 4
}

export function FeaturesShowcase(props: FeaturesShowcaseProps): JSX.Element
```

**Responsibilities**:
- Display feature cards in responsive grid
- Render icons and descriptions
- Support multiple layout options
- Implement hover effects and animations
- Link to detailed feature pages

### Component 4: HowItWorks (Server Component)

**Purpose**: Step-by-step explanation of the platform workflow

**Interface**:
```typescript
interface WorkflowStep {
  step: number
  title: string
  description: string
  icon: IconType
  image?: string
}

interface HowItWorksProps {
  steps: WorkflowStep[]
  layout: 'vertical' | 'horizontal' | 'timeline'
}

export function HowItWorks(props: HowItWorksProps): JSX.Element
```

**Responsibilities**:
- Display numbered workflow steps
- Show visual progression
- Explain user journey clearly
- Support multiple layout formats


### Component 5: AssetCategories (Server Component)

**Purpose**: Showcase different asset types available on the platform

**Interface**:
```typescript
interface AssetCategory {
  id: string
  name: string
  description: string
  image: string
  exampleAssets: string[]
  minInvestment: string
  expectedReturn: string
}

interface AssetCategoriesProps {
  categories: AssetCategory[]
  featured?: string[]
}

export function AssetCategories(props: AssetCategoriesProps): JSX.Element
```

**Responsibilities**:
- Display asset category cards
- Show example assets and investment details
- Implement image optimization
- Link to category-specific pages

### Component 6: TrustIndicators (Server Component)

**Purpose**: Build credibility through social proof, security badges, and testimonials

**Interface**:
```typescript
interface TrustIndicator {
  type: 'security' | 'compliance' | 'partner' | 'testimonial' | 'statistic'
  content: SecurityBadge | ComplianceCert | Partner | Testimonial | Statistic
}

interface SecurityBadge {
  name: string
  logo: string
  description: string
}

interface Testimonial {
  quote: string
  author: string
  role: string
  avatar?: string
  rating?: number
}

interface TrustIndicatorsProps {
  indicators: TrustIndicator[]
}

export function TrustIndicators(props: TrustIndicatorsProps): JSX.Element
```

**Responsibilities**:
- Display security badges and certifications
- Show partner logos
- Render user testimonials
- Display platform statistics


### Component 7: WaitlistCTA (Client Component)

**Purpose**: Primary conversion component with waitlist signup form

**Interface**:
```typescript
'use client'

interface WaitlistCTAProps {
  variant: 'modal' | 'inline' | 'banner'
  position?: 'top' | 'middle' | 'bottom' | 'sticky'
  onSuccess?: (data: WaitlistEntry) => void
  onError?: (error: Error) => void
}

interface WaitlistEntry {
  email: string
  fullName: string
  investorType: 'individual' | 'institutional' | 'accredited'
  interests: string[]
  referralSource?: string
}

export function WaitlistCTA(props: WaitlistCTAProps): JSX.Element
```

**Responsibilities**:
- Render waitlist signup form
- Handle form state and validation
- Submit to API endpoint
- Display success/error messages
- Track conversion events
- Support multiple display variants

### Component 8: WaitlistForm (Client Component)

**Purpose**: Form component for collecting waitlist signup data

**Interface**:
```typescript
'use client'

interface WaitlistFormProps {
  onSubmit: (data: WaitlistEntry) => Promise<void>
  onCancel?: () => void
  isLoading?: boolean
  error?: string
}

interface FormState {
  email: string
  fullName: string
  investorType: 'individual' | 'institutional' | 'accredited'
  interests: string[]
  referralSource: string
  agreedToTerms: boolean
}

interface FormErrors {
  email?: string
  fullName?: string
  investorType?: string
  interests?: string
  agreedToTerms?: string
}

export function WaitlistForm(props: WaitlistFormProps): JSX.Element
```

**Responsibilities**:
- Manage form state with React hooks
- Validate input fields in real-time
- Display validation errors
- Handle form submission
- Show loading states
- Implement accessibility features


### Component 9: FAQ Section (Server Component)

**Purpose**: Answer common questions to reduce friction and build confidence

**Interface**:
```typescript
interface FAQItem {
  id: string
  question: string
  answer: string
  category: 'general' | 'investment' | 'security' | 'technical'
}

interface FAQSectionProps {
  items: FAQItem[]
  categories?: string[]
  expandable?: boolean
}

export function FAQSection(props: FAQSectionProps): JSX.Element
```

**Responsibilities**:
- Display FAQ items by category
- Implement accordion/expandable UI
- Support search functionality
- Provide structured data for SEO

## Data Models

### Model 1: WaitlistEntry

```typescript
interface WaitlistEntry {
  id: string
  email: string
  fullName: string
  investorType: 'individual' | 'institutional' | 'accredited'
  interests: string[]
  referralSource?: string
  ipAddress?: string
  userAgent?: string
  utmParams?: UTMParameters
  status: 'pending' | 'confirmed' | 'invited' | 'converted'
  createdAt: Date
  confirmedAt?: Date
  invitedAt?: Date
  convertedAt?: Date
}

interface UTMParameters {
  source?: string
  medium?: string
  campaign?: string
  term?: string
  content?: string
}
```

**Validation Rules**:
- `email`: Valid email format, unique, required
- `fullName`: 2-100 characters, required
- `investorType`: Must be one of enum values, required
- `interests`: Array of 1-10 items, each 1-50 characters
- `referralSource`: Optional, max 100 characters
- `status`: Must be one of enum values, defaults to 'pending'


### Model 2: LandingPageContent

```typescript
interface LandingPageContent {
  hero: HeroContent
  features: Feature[]
  workflow: WorkflowStep[]
  categories: AssetCategory[]
  trustIndicators: TrustIndicator[]
  faq: FAQItem[]
  metadata: PageMetadata
}

interface HeroContent {
  headline: string
  subheadline: string
  ctaPrimaryText: string
  ctaSecondaryText: string
  backgroundImage: string
  stats: PlatformStats
}

interface PageMetadata {
  title: string
  description: string
  keywords: string[]
  ogImage: string
  canonicalUrl: string
}
```

**Validation Rules**:
- All text fields: Non-empty, sanitized HTML
- URLs: Valid URL format
- Images: Valid image URLs, optimized for web
- Arrays: Non-empty, valid items

### Model 3: WaitlistAnalytics

```typescript
interface WaitlistAnalytics {
  totalSignups: number
  signupsByDate: Record<string, number>
  signupsBySource: Record<string, number>
  signupsByInvestorType: Record<string, number>
  conversionRate: number
  topInterests: Array<{ interest: string; count: number }>
  geographicDistribution: Record<string, number>
}
```

**Validation Rules**:
- All numeric fields: Non-negative integers
- Rates: 0-100 percentage
- Records: Valid key-value pairs


## Key Functions with Formal Specifications

### Function 1: validateWaitlistEntry()

```typescript
function validateWaitlistEntry(data: Partial<WaitlistEntry>): ValidationResult {
  const errors: FormErrors = {}
  
  // Email validation
  if (!data.email || !isValidEmail(data.email)) {
    errors.email = 'Valid email address is required'
  }
  
  // Name validation
  if (!data.fullName || data.fullName.length < 2 || data.fullName.length > 100) {
    errors.fullName = 'Name must be between 2 and 100 characters'
  }
  
  // Investor type validation
  if (!data.investorType || !['individual', 'institutional', 'accredited'].includes(data.investorType)) {
    errors.investorType = 'Please select an investor type'
  }
  
  // Interests validation
  if (!data.interests || data.interests.length === 0) {
    errors.interests = 'Please select at least one interest'
  }
  
  return {
    isValid: Object.keys(errors).length === 0,
    errors
  }
}
```

**Preconditions**:
- `data` is a non-null object
- `data` may contain partial WaitlistEntry fields

**Postconditions**:
- Returns ValidationResult with `isValid` boolean
- If invalid, `errors` object contains field-specific error messages
- If valid, `errors` object is empty
- No mutations to input data

**Loop Invariants**: N/A (no loops)

### Function 2: submitWaitlistEntry()

```typescript
async function submitWaitlistEntry(data: WaitlistEntry): Promise<WaitlistResponse> {
  // Validate input
  const validation = validateWaitlistEntry(data)
  if (!validation.isValid) {
    throw new ValidationError(validation.errors)
  }
  
  // Check for duplicate email
  const existing = await checkExistingEmail(data.email)
  if (existing) {
    throw new DuplicateEmailError('Email already registered')
  }
  
  // Sanitize input
  const sanitized = sanitizeWaitlistEntry(data)
  
  // Save to database
  const entry = await saveWaitlistEntry(sanitized)
  
  // Send confirmation email
  await sendConfirmationEmail(entry.email, entry.fullName)
  
  // Track analytics
  await trackWaitlistSignup(entry)
  
  return {
    success: true,
    entry,
    message: 'Successfully joined the waitlist'
  }
}
```

**Preconditions**:
- `data` is a valid WaitlistEntry object
- Database connection is available
- Email service is configured

**Postconditions**:
- Returns WaitlistResponse with success status
- Entry is saved to database if successful
- Confirmation email is sent if successful
- Analytics event is tracked
- Throws ValidationError if data is invalid
- Throws DuplicateEmailError if email exists
- No partial state changes on error (atomic operation)

**Loop Invariants**: N/A (no loops)


### Function 3: sendConfirmationEmail()

```typescript
async function sendConfirmationEmail(email: string, name: string): Promise<void> {
  const template = getEmailTemplate('waitlist-confirmation')
  const personalizedContent = template.render({ name })
  
  await emailService.send({
    to: email,
    subject: 'Welcome to the Universal Co-Ownership Marketplace Waitlist',
    html: personalizedContent,
    from: 'noreply@coownership.com'
  })
}
```

**Preconditions**:
- `email` is a valid email address
- `name` is a non-empty string
- Email service is configured and available
- Email template exists

**Postconditions**:
- Email is sent to the provided address
- Returns void on success
- Throws EmailServiceError on failure
- No retry logic (handled by email service)

**Loop Invariants**: N/A (no loops)

### Function 4: trackWaitlistSignup()

```typescript
async function trackWaitlistSignup(entry: WaitlistEntry): Promise<void> {
  await analytics.track({
    event: 'waitlist_signup',
    userId: entry.id,
    properties: {
      email: entry.email,
      investorType: entry.investorType,
      interests: entry.interests,
      referralSource: entry.referralSource,
      utmParams: entry.utmParams
    },
    timestamp: entry.createdAt
  })
}
```

**Preconditions**:
- `entry` is a valid WaitlistEntry object
- Analytics service is configured

**Postconditions**:
- Analytics event is tracked
- Returns void on success
- Errors are logged but not thrown (non-blocking)

**Loop Invariants**: N/A (no loops)


## Algorithmic Pseudocode

### Main Waitlist Signup Algorithm

```typescript
async function handleWaitlistSignup(formData: FormData): Promise<Result> {
  // Step 1: Extract and parse form data
  const data = extractFormData(formData)
  
  // Step 2: Client-side validation
  const validation = validateWaitlistEntry(data)
  if (!validation.isValid) {
    return { success: false, errors: validation.errors }
  }
  
  // Step 3: Capture metadata
  const metadata = {
    ipAddress: getClientIP(),
    userAgent: getUserAgent(),
    utmParams: extractUTMParams()
  }
  
  // Step 4: Prepare entry
  const entry: WaitlistEntry = {
    ...data,
    ...metadata,
    status: 'pending',
    createdAt: new Date()
  }
  
  try {
    // Step 5: Submit to backend
    const response = await submitWaitlistEntry(entry)
    
    // Step 6: Handle success
    return {
      success: true,
      data: response.entry,
      message: response.message
    }
  } catch (error) {
    // Step 7: Handle errors
    if (error instanceof DuplicateEmailError) {
      return {
        success: false,
        errors: { email: 'This email is already on the waitlist' }
      }
    }
    
    if (error instanceof ValidationError) {
      return {
        success: false,
        errors: error.errors
      }
    }
    
    // Generic error
    return {
      success: false,
      errors: { general: 'An error occurred. Please try again.' }
    }
  }
}
```

**Preconditions**:
- `formData` is a valid FormData object
- Client has network connectivity
- Backend API is available

**Postconditions**:
- Returns Result object with success status
- If successful, entry is saved and confirmation email sent
- If failed, appropriate error messages returned
- No partial state changes on error

**Loop Invariants**: N/A (no loops)


### Email Validation Algorithm

```typescript
function isValidEmail(email: string): boolean {
  // Step 1: Check basic format
  if (!email || typeof email !== 'string') {
    return false
  }
  
  // Step 2: Trim whitespace
  email = email.trim()
  
  // Step 3: Check length constraints
  if (email.length < 3 || email.length > 254) {
    return false
  }
  
  // Step 4: Regex validation
  const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/
  if (!emailRegex.test(email)) {
    return false
  }
  
  // Step 5: Check for common typos
  const commonTypos = ['gmial.com', 'yahooo.com', 'hotmial.com']
  const domain = email.split('@')[1]
  if (commonTypos.includes(domain)) {
    return false
  }
  
  // Step 6: All checks passed
  return true
}
```

**Preconditions**:
- `email` parameter is provided (may be any type)

**Postconditions**:
- Returns boolean indicating validity
- `true` if and only if email passes all validation checks
- No mutations to input parameter

**Loop Invariants**: N/A (no loops)

### Duplicate Check Algorithm

```typescript
async function checkExistingEmail(email: string): Promise<boolean> {
  // Step 1: Normalize email
  const normalized = email.toLowerCase().trim()
  
  // Step 2: Query database
  const result = await db.query(
    'SELECT id FROM waitlist_entries WHERE LOWER(email) = $1 LIMIT 1',
    [normalized]
  )
  
  // Step 3: Return existence check
  return result.rows.length > 0
}
```

**Preconditions**:
- `email` is a non-empty string
- Database connection is available
- `waitlist_entries` table exists

**Postconditions**:
- Returns boolean indicating if email exists
- `true` if email found in database
- `false` if email not found
- Case-insensitive comparison
- No side effects on database

**Loop Invariants**: N/A (no loops)


## Example Usage

### Example 1: Basic Waitlist Form Usage

```typescript
// components/WaitlistModal.tsx
'use client'

import { useState } from 'react'
import { WaitlistForm } from './WaitlistForm'

export function WaitlistModal() {
  const [isOpen, setIsOpen] = useState(false)
  const [isSuccess, setIsSuccess] = useState(false)
  
  const handleSubmit = async (data: WaitlistEntry) => {
    const response = await fetch('/api/waitlist', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(data)
    })
    
    if (!response.ok) {
      throw new Error('Failed to submit')
    }
    
    setIsSuccess(true)
    setTimeout(() => setIsOpen(false), 2000)
  }
  
  return (
    <>
      <button onClick={() => setIsOpen(true)}>
        Join Waitlist
      </button>
      
      {isOpen && (
        <div className="modal">
          {isSuccess ? (
            <div className="success-message">
              <h3>Welcome to the waitlist!</h3>
              <p>Check your email for confirmation.</p>
            </div>
          ) : (
            <WaitlistForm
              onSubmit={handleSubmit}
              onCancel={() => setIsOpen(false)}
            />
          )}
        </div>
      )}
    </>
  )
}
```

### Example 2: API Route Handler

```typescript
// app/api/waitlist/route.ts
import { NextRequest, NextResponse } from 'next/server'
import { submitWaitlistEntry } from '@/lib/waitlist'

export async function POST(request: NextRequest) {
  try {
    const data = await request.json()
    
    // Add metadata
    const entry = {
      ...data,
      ipAddress: request.ip,
      userAgent: request.headers.get('user-agent'),
      utmParams: extractUTMFromHeaders(request)
    }
    
    const result = await submitWaitlistEntry(entry)
    
    return NextResponse.json(result, { status: 201 })
  } catch (error) {
    if (error instanceof DuplicateEmailError) {
      return NextResponse.json(
        { error: 'Email already registered' },
        { status: 409 }
      )
    }
    
    if (error instanceof ValidationError) {
      return NextResponse.json(
        { error: 'Invalid data', details: error.errors },
        { status: 400 }
      )
    }
    
    return NextResponse.json(
      { error: 'Internal server error' },
      { status: 500 }
    )
  }
}
```


### Example 3: Complete Landing Page Integration

```typescript
// app/landing/page.tsx
import { HeroSection } from '@/components/landing/HeroSection'
import { FeaturesShowcase } from '@/components/landing/FeaturesShowcase'
import { HowItWorks } from '@/components/landing/HowItWorks'
import { AssetCategories } from '@/components/landing/AssetCategories'
import { TrustIndicators } from '@/components/landing/TrustIndicators'
import { WaitlistCTA } from '@/components/landing/WaitlistCTA'
import { FAQSection } from '@/components/landing/FAQSection'
import { getLandingPageContent } from '@/lib/content'

export const metadata = {
  title: 'Universal Co-Ownership Marketplace | Fractional Asset Ownership',
  description: 'Invest in luxury assets through blockchain-powered fractional ownership. Buy, sell, and govern real-world assets with crypto.',
  keywords: ['fractional ownership', 'blockchain', 'real estate', 'luxury assets']
}

export default async function LandingPage() {
  const content = await getLandingPageContent()
  
  return (
    <main className="landing-page">
      <HeroSection
        headline={content.hero.headline}
        subheadline={content.hero.subheadline}
        ctaPrimary={{ text: 'Join Waitlist', href: '#waitlist' }}
        ctaSecondary={{ text: 'Learn More', href: '#features' }}
        stats={content.hero.stats}
      />
      
      <FeaturesShowcase
        features={content.features}
        layout="grid"
        columns={3}
      />
      
      <HowItWorks
        steps={content.workflow}
        layout="horizontal"
      />
      
      <AssetCategories
        categories={content.categories}
        featured={['real-estate', 'yachts', 'private-jets']}
      />
      
      <TrustIndicators
        indicators={content.trustIndicators}
      />
      
      <WaitlistCTA
        variant="inline"
        position="middle"
      />
      
      <FAQSection
        items={content.faq}
        expandable={true}
      />
      
      <WaitlistCTA
        variant="banner"
        position="bottom"
      />
    </main>
  )
}
```


## Correctness Properties

### Property 1: Email Uniqueness
```typescript
// For all waitlist entries e1 and e2 in the database:
// If e1.email.toLowerCase() === e2.email.toLowerCase(), then e1.id === e2.id
∀ e1, e2 ∈ WaitlistEntries: 
  normalize(e1.email) = normalize(e2.email) ⟹ e1.id = e2.id
```

### Property 2: Validation Consistency
```typescript
// If validation passes, all required fields are present and valid
∀ entry ∈ WaitlistEntry:
  validateWaitlistEntry(entry).isValid = true ⟹
    (entry.email ≠ null ∧ isValidEmail(entry.email) ∧
     entry.fullName ≠ null ∧ entry.fullName.length ≥ 2 ∧
     entry.investorType ∈ {'individual', 'institutional', 'accredited'} ∧
     entry.interests.length > 0)
```

### Property 3: Atomic Submission
```typescript
// Submission either fully succeeds or fully fails (no partial state)
∀ entry ∈ WaitlistEntry:
  submitWaitlistEntry(entry) ⟹
    (entry ∈ Database ∧ emailSent(entry.email) ∧ analyticsTracked(entry)) ∨
    (entry ∉ Database ∧ ¬emailSent(entry.email) ∧ ¬analyticsTracked(entry))
```

### Property 4: Status Progression
```typescript
// Status can only progress forward, never backward
∀ entry ∈ WaitlistEntry:
  entry.status = 'pending' ⟹ next(entry.status) ∈ {'pending', 'confirmed', 'invited', 'converted'}
  entry.status = 'confirmed' ⟹ next(entry.status) ∈ {'confirmed', 'invited', 'converted'}
  entry.status = 'invited' ⟹ next(entry.status) ∈ {'invited', 'converted'}
  entry.status = 'converted' ⟹ next(entry.status) = 'converted'
```

### Property 5: Timestamp Ordering
```typescript
// Timestamps must be in chronological order
∀ entry ∈ WaitlistEntry:
  entry.confirmedAt ≠ null ⟹ entry.confirmedAt ≥ entry.createdAt
  entry.invitedAt ≠ null ⟹ entry.invitedAt ≥ entry.confirmedAt
  entry.convertedAt ≠ null ⟹ entry.convertedAt ≥ entry.invitedAt
```


## Error Handling

### Error Scenario 1: Duplicate Email

**Condition**: User attempts to register with an email already in the waitlist
**Response**: Return 409 Conflict status with clear message
**Recovery**: Display message "You're already on the waitlist! Check your email for confirmation."
**User Action**: User can check their email or contact support

### Error Scenario 2: Invalid Email Format

**Condition**: User submits malformed email address
**Response**: Client-side validation prevents submission
**Recovery**: Display inline error "Please enter a valid email address"
**User Action**: User corrects email format and resubmits

### Error Scenario 3: Network Failure

**Condition**: API request fails due to network issues
**Response**: Catch network error and display user-friendly message
**Recovery**: Enable retry button, preserve form data
**User Action**: User can retry submission without re-entering data

### Error Scenario 4: Email Service Failure

**Condition**: Confirmation email fails to send
**Response**: Log error, save entry to database, queue email for retry
**Recovery**: Background job retries email delivery
**User Action**: User sees success message, email arrives later

### Error Scenario 5: Database Connection Failure

**Condition**: Database is unavailable during submission
**Response**: Return 503 Service Unavailable
**Recovery**: Display maintenance message, suggest trying again later
**User Action**: User waits and retries later

### Error Scenario 6: Rate Limiting

**Condition**: Too many submissions from same IP address
**Response**: Return 429 Too Many Requests
**Recovery**: Display cooldown message with time remaining
**User Action**: User waits before retrying


## Testing Strategy

### Unit Testing Approach

Test individual functions and components in isolation:

**Validation Functions**:
- Test `isValidEmail()` with valid and invalid emails
- Test `validateWaitlistEntry()` with complete and incomplete data
- Test edge cases: empty strings, null values, special characters

**Form Components**:
- Test form state management
- Test validation error display
- Test submission handling
- Test loading states

**API Route Handlers**:
- Test successful submission
- Test duplicate email handling
- Test validation error responses
- Test error scenarios

**Coverage Goals**: 80% code coverage for critical paths

### Property-Based Testing Approach

Use property-based testing to verify invariants across many generated inputs:

**Property Test Library**: fast-check (for TypeScript/JavaScript)

**Properties to Test**:

1. **Email Validation Idempotency**:
   - Property: `isValidEmail(email) === isValidEmail(email)` for all inputs
   - Ensures validation is deterministic

2. **Validation Completeness**:
   - Property: If validation passes, all required fields are present
   - Generates random WaitlistEntry objects
   - Verifies that valid entries have all required fields

3. **Error Message Consistency**:
   - Property: Invalid entries always produce specific error messages
   - Generates invalid entries
   - Verifies appropriate error messages are returned

4. **Timestamp Ordering**:
   - Property: Timestamps are always in chronological order
   - Generates entries with various timestamp combinations
   - Verifies ordering constraints

### Integration Testing Approach

Test complete workflows end-to-end:

**Waitlist Signup Flow**:
1. User opens landing page
2. User clicks "Join Waitlist" button
3. User fills out form
4. User submits form
5. Verify entry saved to database
6. Verify confirmation email sent
7. Verify analytics tracked
8. Verify success message displayed

**Duplicate Prevention Flow**:
1. User submits waitlist form
2. User attempts to submit again with same email
3. Verify duplicate error message
4. Verify no duplicate database entry

**Error Recovery Flow**:
1. Simulate network failure
2. Verify error message displayed
3. Verify retry functionality
4. Verify form data preserved


## Performance Considerations

### Page Load Performance

**Target Metrics**:
- First Contentful Paint (FCP): < 1.5s
- Largest Contentful Paint (LCP): < 2.5s
- Time to Interactive (TTI): < 3.5s
- Cumulative Layout Shift (CLS): < 0.1

**Optimization Strategies**:
- Server-side render hero section for immediate visibility
- Lazy load below-the-fold components
- Optimize images with Next.js Image component
- Minimize JavaScript bundle size
- Use font-display: swap for web fonts
- Implement critical CSS inlining

### Form Submission Performance

**Target**: < 500ms response time for waitlist submission

**Optimization Strategies**:
- Use database indexes on email column
- Implement connection pooling
- Cache email templates
- Async email sending (non-blocking)
- Batch analytics events

### Scalability Considerations

**Expected Load**:
- 10,000 page views per day
- 500 waitlist signups per day
- Peak: 100 concurrent users

**Scaling Strategies**:
- CDN for static assets
- Database read replicas for analytics
- Email queue for async processing
- Rate limiting to prevent abuse
- Horizontal scaling with load balancer


## Security Considerations

### Input Validation and Sanitization

**Threats**:
- SQL injection
- XSS attacks
- Email header injection
- CSRF attacks

**Mitigations**:
- Parameterized database queries
- HTML sanitization for all user inputs
- Email validation and sanitization
- CSRF tokens for form submissions
- Content Security Policy headers
- Rate limiting on submission endpoint

### Data Privacy

**Considerations**:
- GDPR compliance for EU users
- CCPA compliance for California users
- Data retention policies
- Right to deletion
- Consent management

**Implementation**:
- Store minimal required data
- Encrypt sensitive data at rest
- Implement data deletion endpoint
- Provide privacy policy link
- Obtain explicit consent via checkbox

### Rate Limiting

**Strategy**:
- 5 submissions per IP per hour
- 10 submissions per email per day
- Exponential backoff for repeated attempts

**Implementation**:
```typescript
// Rate limiting middleware
const rateLimiter = rateLimit({
  windowMs: 60 * 60 * 1000, // 1 hour
  max: 5, // 5 requests per hour
  message: 'Too many submissions, please try again later'
})
```

### Bot Prevention

**Strategies**:
- Honeypot fields (hidden from humans)
- Time-based validation (too fast = bot)
- User agent validation
- reCAPTCHA for suspicious activity

**Implementation**:
- Add hidden form field
- Track form interaction time
- Validate minimum interaction time (3 seconds)
- Trigger CAPTCHA after failed attempts


## Dependencies

### Frontend Dependencies

**Core Framework**:
- `next@15.x` - React framework with App Router
- `react@19.x` - UI library
- `react-dom@19.x` - React DOM renderer
- `typescript@5.x` - Type safety

**UI and Styling**:
- `tailwindcss@4.x` - Utility-first CSS framework
- `@headlessui/react@2.x` - Unstyled accessible components
- `framer-motion@11.x` - Animation library
- `lucide-react@0.x` - Icon library

**Form Management**:
- `react-hook-form@7.x` - Form state management
- `zod@3.x` - Schema validation

**Analytics**:
- `@vercel/analytics@1.x` - Web analytics
- `posthog-js@1.x` - Product analytics (optional)

### Backend Dependencies

**Database**:
- PostgreSQL 16+ with `waitlist_entries` table
- Connection pooling via existing backend

**Email Service**:
- SendGrid API or AWS SES
- Email templates stored in database or file system

**API Integration**:
- Existing Rust backend API
- New endpoint: `POST /api/waitlist/register`

### External Services

**Required**:
- Email delivery service (SendGrid/AWS SES)
- Database (PostgreSQL)

**Optional**:
- Analytics platform (PostHog, Mixpanel)
- A/B testing platform (Optimizely, VWO)
- reCAPTCHA for bot prevention
- CDN for asset delivery (Cloudflare, CloudFront)

### Development Dependencies

**Testing**:
- `@playwright/test@1.x` - E2E testing
- `vitest@1.x` - Unit testing
- `@testing-library/react@14.x` - Component testing
- `fast-check@3.x` - Property-based testing

**Code Quality**:
- `eslint@9.x` - Linting
- `prettier@3.x` - Code formatting
- `typescript-eslint@7.x` - TypeScript linting
