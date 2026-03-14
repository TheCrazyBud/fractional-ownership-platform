# Frontend Architecture

## Overview

The frontend is built using Next.js 15 with the App Router, providing a modern, performant, and SEO-friendly application for the Co-Ownership Marketplace Platform.

## Technology Decisions

### Next.js 15 (App Router)
- **Server Components**: Default server-side rendering for better performance
- **Client Components**: Used only where interactivity is needed (marked with 'use client')
- **File-based Routing**: Intuitive routing structure in the `app/` directory
- **API Routes**: Can be added in `app/api/` for backend-for-frontend patterns

### Tailwind CSS 4
- **Utility-First**: Rapid UI development with utility classes
- **Responsive Design**: Mobile-first approach with responsive utilities
- **Customization**: Easy theming and design system implementation

### TypeScript
- **Type Safety**: Catch errors at compile time
- **Better DX**: Improved autocomplete and documentation
- **Maintainability**: Easier refactoring and code understanding

## Directory Structure

```
frontend/
├── app/                          # Next.js App Router
│   ├── layout.tsx               # Root layout (navigation, footer)
│   ├── page.tsx                 # Home page
│   ├── assets/                  # Asset-related pages
│   │   ├── page.tsx            # Asset listing
│   │   └── [id]/page.tsx       # Asset detail (dynamic route)
│   ├── portfolio/page.tsx       # User portfolio
│   ├── governance/page.tsx      # Governance interface
│   ├── market/page.tsx          # Secondary market
│   └── profile/page.tsx         # User profile
│
├── components/                   # Reusable components
│   ├── Navigation.tsx           # Main navigation bar
│   └── Footer.tsx               # Footer component
│
├── lib/                         # Utilities and configurations
│   ├── api.ts                  # API client wrapper
│   ├── types.ts                # TypeScript type definitions
│   └── utils.ts                # Helper functions
│
├── public/                      # Static assets
│   └── *.svg                   # Icons and images
│
├── .env.local                   # Environment variables (gitignored)
├── .env.example                 # Environment template
├── next.config.ts               # Next.js configuration
├── tailwind.config.ts           # Tailwind configuration
└── tsconfig.json                # TypeScript configuration
```

## Routing Structure

### Public Routes
- `/` - Landing page with platform overview
- `/assets` - Browse all available assets
- `/assets/[id]` - Detailed view of a specific asset

### Protected Routes (require wallet connection)
- `/portfolio` - User's owned assets and performance
- `/governance` - Proposals and voting interface
- `/market` - Secondary market trading
- `/profile` - User settings and KYC status

## Data Flow

### API Communication
```
Component → lib/api.ts → Backend API → Response → Component
```

1. Components call functions from `lib/api.ts`
2. API functions handle authentication, headers, and error handling
3. Responses are typed using interfaces from `lib/types.ts`
4. Components update UI based on response data

### State Management
Currently using React's built-in state management:
- `useState` for local component state
- `useContext` for global state (to be implemented)
- Server Components for data fetching where possible

Future considerations:
- Zustand or Jotai for global state
- React Query for server state management
- SWR for data fetching and caching

## Component Patterns

### Server Components (Default)
```tsx
// app/assets/page.tsx
export default function AssetsPage() {
  // Can fetch data directly
  // No client-side JavaScript by default
  return <div>...</div>;
}
```

### Client Components
```tsx
// components/Navigation.tsx
'use client';

import { useState } from 'react';

export default function Navigation() {
  // Can use hooks and browser APIs
  const [isOpen, setIsOpen] = useState(false);
  return <nav>...</nav>;
}
```

### Dynamic Routes
```tsx
// app/assets/[id]/page.tsx
export default async function AssetDetailPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = await params;
  // Fetch asset data using id
  return <div>...</div>;
}
```

## Styling Approach

### Tailwind Utilities
```tsx
<div className="container mx-auto px-4 py-8">
  <h1 className="text-3xl font-bold mb-6">Title</h1>
</div>
```

### Responsive Design
```tsx
<div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
  {/* Mobile: 1 column, Tablet: 2 columns, Desktop: 3 columns */}
</div>
```

### Component Variants
For complex components, consider using a utility like `clsx` or `cva`:
```tsx
import clsx from 'clsx';

<button className={clsx(
  'px-4 py-2 rounded',
  variant === 'primary' && 'bg-blue-600 text-white',
  variant === 'secondary' && 'bg-gray-200 text-gray-800'
)}>
  Click me
</button>
```

## Performance Considerations

### Image Optimization
```tsx
import Image from 'next/image';

<Image
  src="/asset.jpg"
  alt="Asset"
  width={400}
  height={300}
  priority // For above-the-fold images
/>
```

### Code Splitting
- Automatic with Next.js App Router
- Dynamic imports for heavy components:
```tsx
import dynamic from 'next/dynamic';

const HeavyComponent = dynamic(() => import('./HeavyComponent'), {
  loading: () => <p>Loading...</p>,
});
```

### Caching Strategy
- Static pages: Pre-rendered at build time
- Dynamic pages: Server-rendered on demand
- API responses: Cache with appropriate headers
- Client-side: Use React Query or SWR for caching

## Security Considerations

### Environment Variables
- Prefix public variables with `NEXT_PUBLIC_`
- Never expose sensitive keys in client-side code
- Use server-side API routes for sensitive operations

### Authentication
- Store JWT tokens in httpOnly cookies (preferred) or localStorage
- Validate tokens on every API request
- Implement CSRF protection for state-changing operations

### Input Validation
- Validate all user inputs on both client and server
- Sanitize data before rendering
- Use TypeScript for type safety

## Testing Strategy (To Be Implemented)

### Unit Tests
- Test utility functions in `lib/`
- Test component logic
- Use Jest and React Testing Library

### Integration Tests
- Test user flows (registration, purchase, voting)
- Test API integration
- Use Playwright or Cypress

### E2E Tests
- Test critical paths (Task 18.10)
- Test across different browsers
- Automate in CI/CD pipeline

## Deployment

### Build Process
```bash
npm run build    # Creates optimized production build
npm start        # Starts production server
```

### Environment-Specific Builds
- Development: `npm run dev`
- Staging: Build with staging environment variables
- Production: Build with production environment variables

### Hosting Options
- **Vercel**: Recommended (built by Next.js creators)
- **AWS**: CloudFront + S3 for static, ECS for server
- **Docker**: Containerized deployment

## Future Enhancements

### Planned Features
1. Wallet integration (Solana Wallet Adapter)
2. Real-time updates (WebSocket connection)
3. Push notifications (Service Workers)
4. Offline support (PWA)
5. Mobile app (React Native code sharing)

### Performance Optimizations
1. Implement React Query for data fetching
2. Add service worker for caching
3. Optimize bundle size with tree shaking
4. Implement virtual scrolling for large lists

### Developer Experience
1. Add Storybook for component documentation
2. Implement pre-commit hooks (Husky)
3. Add automated testing in CI/CD
4. Set up error tracking (Sentry)

## Resources

- [Next.js Documentation](https://nextjs.org/docs)
- [React Documentation](https://react.dev)
- [Tailwind CSS Documentation](https://tailwindcss.com/docs)
- [TypeScript Documentation](https://www.typescriptlang.org/docs)
