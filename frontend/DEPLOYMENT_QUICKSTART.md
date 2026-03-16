# Quick Deployment Guide

## Deploy to Vercel in 3 Steps

### Step 1: Push to Git

```bash
git add .
git commit -m "Prepare landing page for deployment"
git push origin main
```

### Step 2: Deploy via Vercel Dashboard

1. Go to https://vercel.com/dashboard
2. Click "Add New..." → "Project"
3. Import your Git repository
4. Configure:
   - **Root Directory**: `frontend`
   - **Build Command**: `npm run build`
   - **Install Command**: `npm install --force --ignore-scripts`
5. Add environment variable:
   - `NEXT_PUBLIC_API_URL` = Your backend URL
6. Click "Deploy"

### Step 3: Test Your Site

Visit the deployment URL and test the waitlist form.

## Alternative: Deploy via CLI

```bash
# Install Vercel CLI
npm install -g vercel

# Login
vercel login

# Deploy (from frontend directory)
cd frontend
vercel

# Deploy to production
vercel --prod
```

## Set Backend URL

After deployment, set your backend API URL:

```bash
vercel env add NEXT_PUBLIC_API_URL production
```

Enter your backend URL when prompted (e.g., `https://api.yourapp.com`)

## Need Help?

See [VERCEL_DEPLOYMENT.md](./VERCEL_DEPLOYMENT.md) for detailed instructions.

## Quick Troubleshooting

**Build fails?**
- Check `package.json` dependencies
- Try `npm install --force` locally first

**API not working?**
- Verify `NEXT_PUBLIC_API_URL` is set
- Check backend is deployed and accessible
- Test backend URL directly in browser

**Page not found?**
- Verify root directory is set to `frontend`
- Check `app/landing/page.tsx` exists
- Redeploy the project
