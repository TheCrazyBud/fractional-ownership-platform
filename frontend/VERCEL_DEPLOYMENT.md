# Vercel Deployment Guide - Landing Page

This guide will help you deploy the landing page to Vercel.

## Prerequisites

1. A Vercel account (sign up at https://vercel.com)
2. Git repository with your code pushed
3. Backend API deployed and accessible (or use mock data for testing)

## Deployment Steps

### Option 1: Deploy via Vercel Dashboard (Recommended)

1. **Go to Vercel Dashboard**
   - Visit https://vercel.com/dashboard
   - Click "Add New..." → "Project"

2. **Import Git Repository**
   - Connect your Git provider (GitHub, GitLab, or Bitbucket)
   - Select your repository
   - Click "Import"

3. **Configure Project**
   - **Framework Preset**: Next.js (auto-detected)
   - **Root Directory**: `frontend`
   - **Build Command**: `npm run build`
   - **Output Directory**: `.next` (default)
   - **Install Command**: `npm install --force --ignore-scripts`

4. **Set Environment Variables**
   Click "Environment Variables" and add:
   
   ```
   NEXT_PUBLIC_API_URL=https://your-backend-api.com
   ```
   
   Replace `https://your-backend-api.com` with your actual backend URL.
   
   **Important**: If you don't have a backend deployed yet, you can:
   - Use `http://localhost:8083` for testing (won't work in production)
   - Deploy the backend first (see Backend Deployment section below)
   - Or temporarily comment out the backend call in the API route

5. **Deploy**
   - Click "Deploy"
   - Wait for the build to complete (2-5 minutes)
   - Your site will be live at `https://your-project.vercel.app`

### Option 2: Deploy via Vercel CLI

1. **Install Vercel CLI**
   ```bash
   npm install -g vercel
   ```

2. **Login to Vercel**
   ```bash
   vercel login
   ```

3. **Deploy from frontend directory**
   ```bash
   cd frontend
   vercel
   ```

4. **Follow the prompts**
   - Set up and deploy: Yes
   - Which scope: Select your account
   - Link to existing project: No
   - Project name: (enter your project name)
   - Directory: `./` (current directory)
   - Override settings: No

5. **Set environment variables**
   ```bash
   vercel env add NEXT_PUBLIC_API_URL
   ```
   Enter your backend API URL when prompted.

6. **Deploy to production**
   ```bash
   vercel --prod
   ```

## Environment Variables

### Required Variables

| Variable | Description | Example |
|----------|-------------|---------|
| `NEXT_PUBLIC_API_URL` | Backend API base URL | `https://api.yourapp.com` |

### Optional Variables

| Variable | Description | Example |
|----------|-------------|---------|
| `NEXT_PUBLIC_GA_ID` | Google Analytics ID | `G-XXXXXXXXXX` |
| `NEXT_PUBLIC_HOTJAR_ID` | Hotjar tracking ID | `1234567` |

## Backend Deployment Options

Your landing page needs a backend API to store waitlist entries. Here are your options:

### Option 1: Deploy Rust Backend (Recommended for Production)

You'll need to deploy the Rust backend to a service that supports it:

1. **Railway** (Easiest)
   - Visit https://railway.app
   - Create new project from GitHub repo
   - Set root directory to `backend`
   - Add PostgreSQL database
   - Set environment variables from `.env`
   - Deploy

2. **Fly.io**
   - Install flyctl: https://fly.io/docs/hands-on/install-flyctl/
   - Create Dockerfile in backend directory
   - Run `fly launch` in backend directory
   - Add PostgreSQL: `fly postgres create`
   - Deploy: `fly deploy`

3. **Render**
   - Visit https://render.com
   - Create new Web Service
   - Connect GitHub repo
   - Set root directory to `backend`
   - Add PostgreSQL database
   - Deploy

### Option 2: Use Vercel Postgres (Serverless)

If you want to keep everything on Vercel:

1. Add Vercel Postgres to your project
2. Create a serverless API route in Next.js to handle waitlist
3. Store data directly in Vercel Postgres
4. Update the waitlist form to use the Next.js API route

### Option 3: Mock Backend (Testing Only)

For testing the frontend without a backend:

1. Comment out the backend fetch in `app/api/waitlist/route.ts`
2. Return mock success response
3. This is only for UI testing - no data will be saved

## Post-Deployment

### 1. Test the Landing Page

Visit your deployed URL and test:
- Page loads correctly
- All sections render properly
- Waitlist form submission works
- Form validation works
- Success/error messages display

### 2. Set Up Custom Domain (Optional)

1. Go to your project settings in Vercel
2. Click "Domains"
3. Add your custom domain
4. Follow DNS configuration instructions

### 3. Configure Analytics (Optional)

Add analytics environment variables:
```bash
vercel env add NEXT_PUBLIC_GA_ID production
vercel env add NEXT_PUBLIC_HOTJAR_ID production
```

### 4. Monitor Performance

- Check Vercel Analytics dashboard
- Monitor API response times
- Check error logs in Vercel dashboard

## Troubleshooting

### Build Fails

**Error**: `Module not found` or dependency errors
**Solution**: 
- Check that all dependencies are in `package.json`
- Try `npm install --force --ignore-scripts` locally
- Check build logs for specific errors

### API Calls Fail

**Error**: `Failed to fetch` or CORS errors
**Solution**:
- Verify `NEXT_PUBLIC_API_URL` is set correctly
- Check backend is deployed and accessible
- Verify backend CORS settings allow your Vercel domain

### Environment Variables Not Working

**Error**: Variables are undefined
**Solution**:
- Ensure variables start with `NEXT_PUBLIC_` for client-side access
- Redeploy after adding environment variables
- Check variable names match exactly

### Page Not Found

**Error**: 404 on `/landing`
**Solution**:
- Verify `app/landing/page.tsx` exists
- Check file structure is correct
- Redeploy the project

## Updating the Deployment

### Automatic Deployments

Vercel automatically deploys when you push to your main branch:
```bash
git add .
git commit -m "Update landing page"
git push origin main
```

### Manual Deployments

Using Vercel CLI:
```bash
cd frontend
vercel --prod
```

## Rollback

If something goes wrong:

1. Go to Vercel dashboard
2. Click on your project
3. Go to "Deployments"
4. Find a previous working deployment
5. Click "..." → "Promote to Production"

## Support

- Vercel Documentation: https://vercel.com/docs
- Next.js Documentation: https://nextjs.org/docs
- Vercel Support: https://vercel.com/support

## Security Checklist

Before going live:

- [ ] Environment variables are set correctly
- [ ] Backend API is secured with rate limiting
- [ ] CORS is configured properly
- [ ] Form validation is working
- [ ] Email validation is working
- [ ] No sensitive data in client-side code
- [ ] HTTPS is enabled (automatic on Vercel)
- [ ] Custom domain is configured (if applicable)

## Performance Optimization

Vercel automatically optimizes:
- Image optimization
- Code splitting
- Edge caching
- Compression

Additional optimizations:
- Use Next.js Image component for images
- Lazy load components below the fold
- Minimize bundle size
- Enable analytics to monitor performance

## Cost Estimation

Vercel Free Tier includes:
- Unlimited deployments
- 100 GB bandwidth per month
- Automatic HTTPS
- Preview deployments

For production with high traffic, consider:
- Pro plan: $20/month per member
- Includes 1 TB bandwidth
- Advanced analytics
- Team collaboration features
