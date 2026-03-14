# Wallet Authentication Stuck Issue - Debugging Guide

## Problem
After signing the message in the wallet, the authentication gets stuck on "Authenticating..." and never completes.

## Changes Made

### 1. Enhanced Logging in Wallet Hooks
Added comprehensive console logging to both `useSolanaWallet.ts` and `useEthereumWallet.ts`:

- Log when authentication starts
- Log when requesting signature from wallet
- Log when signature is obtained
- Log when sending request to backend
- Log backend response
- Log when storing authentication data
- Log success/failure

### 2. Better Error Handling
- Check if token exists in response
- Throw explicit error if no token received
- Better error messages for debugging

## How to Debug

### Step 1: Open Browser Console
1. Open your browser's Developer Tools (F12)
2. Go to the Console tab
3. Clear the console
4. Try connecting and authenticating your wallet

### Step 2: Look for These Log Messages

**Expected Flow (Solana):**
```
[Solana] Starting authentication for: <wallet_address>
[Solana] Requesting signature from wallet...
[Solana] Signature obtained successfully
[Solana] Sending authentication request to backend...
[API] POST http://localhost:8083/api/auth/wallet
[API] Response status: 200 OK
[API] Success response: { token: "..." }
[Solana] Backend response: { token: "..." }
[Solana] Storing authentication data...
[Solana] Authentication successful!
```

**Expected Flow (Ethereum):**
```
[Ethereum] Starting authentication for: <wallet_address>
[Ethereum] Requesting signature from wallet...
[Ethereum] Signature obtained successfully
[Ethereum] Sending authentication request to backend...
[API] POST http://localhost:8083/api/auth/wallet
[API] Response status: 200 OK
[API] Success response: { token: "..." }
[Ethereum] Backend response: { token: "..." }
[Ethereum] Storing authentication data...
[Ethereum] Authentication successful!
```

### Step 3: Identify Where It Gets Stuck

#### If stuck after "Requesting signature from wallet..."
- **Problem**: Wallet popup not appearing or user not signing
- **Solution**: 
  - Check if wallet popup is blocked by browser
  - Check if wallet extension is unlocked
  - Try refreshing the page and reconnecting

#### If stuck after "Sending authentication request to backend..."
- **Problem**: Backend not responding or returning error
- **Solution**:
  - Check if backend is running: `http://localhost:8083/api/auth/verify`
  - Check backend logs for errors
  - Check network tab in browser DevTools for failed requests

#### If you see "No token received from backend"
- **Problem**: Backend response format is wrong
- **Solution**:
  - Check backend logs
  - Verify `/api/auth/wallet` endpoint is working
  - Check if backend is returning `{ token: "..." }`

#### If you see "Network error"
- **Problem**: Cannot connect to backend
- **Solution**:
  - Verify backend is running on port 8083
  - Check CORS settings
  - Check firewall/antivirus blocking connections

### Step 4: Check localStorage

After authentication should complete, check localStorage:

```javascript
// In browser console:
localStorage.getItem('solana_auth')  // For Solana
localStorage.getItem('eth_auth')     // For Ethereum
localStorage.getItem('active_wallet')
```

Should see:
```json
{
  "token": "eyJ...",
  "address": "wallet_address",
  "timestamp": 1234567890
}
```

## Common Issues and Solutions

### Issue 1: Authentication Completes But UI Still Shows "Authenticating"
**Cause**: State not updating properly in React component

**Solution**:
1. Check if `WalletStatus` component is receiving updated state
2. Verify `useWallet()` hook is returning correct values
3. Try hard refresh (Ctrl+Shift+R)

### Issue 2: Backend Returns 401 Unauthorized
**Cause**: Backend auth endpoint not working

**Solution**:
1. Check if backend has `/api/auth/wallet` endpoint registered
2. Verify `authenticate_wallet` handler exists in `backend/src/handlers/auth.rs`
3. Check backend logs for errors

### Issue 3: CORS Error
**Cause**: Backend not allowing requests from frontend origin

**Solution**:
1. Check backend CORS configuration
2. Verify frontend URL is in allowed origins
3. Check if backend is running with correct CORS settings

### Issue 4: Signature Verification Fails
**Cause**: Backend trying to verify signature but failing

**Solution**:
1. For testing, backend should accept `no-signature-testing` as fallback
2. Check `create_wallet_token` method in `backend/src/services/auth.rs`
3. Verify signature verification is not blocking authentication

## Testing the Fix

### Test 1: Solana Wallet
1. Clear localStorage: `localStorage.clear()`
2. Refresh page
3. Click "Connect Wallet"
4. Select Phantom wallet
5. Approve connection
6. Watch console logs
7. Sign authentication message
8. Should see "Solana wallet connected!" notification

### Test 2: Ethereum Wallet
1. Clear localStorage: `localStorage.clear()`
2. Refresh page
3. Click "Connect Wallet"
4. Select MetaMask
5. Approve connection
6. Watch console logs
7. Sign authentication message
8. Should see "Ethereum wallet connected!" notification

## Backend Verification

### Check Backend Endpoint
```bash
# Test the endpoint directly
curl -X POST http://localhost:8083/api/auth/wallet \
  -H "Content-Type: application/json" \
  -d '{
    "walletAddress": "test123",
    "message": "test message",
    "signature": "no-signature-testing"
  }'
```

Expected response:
```json
{
  "token": "eyJ..."
}
```

### Check Backend Logs
Look for:
```
[INFO] POST /api/auth/wallet
[INFO] Creating wallet token for: test123
[INFO] Token created successfully
```

## If Still Stuck

1. **Clear all browser data**:
   - localStorage
   - sessionStorage
   - Cookies
   - Cache

2. **Restart backend**:
   ```bash
   # Stop backend
   # Start backend again
   cargo run
   ```

3. **Check for JavaScript errors**:
   - Look for any red errors in console
   - Check if any promises are rejected
   - Verify no TypeScript compilation errors

4. **Try different wallet**:
   - If Phantom doesn't work, try Solflare
   - If MetaMask doesn't work, try Coinbase Wallet

5. **Check browser compatibility**:
   - Try Chrome/Brave
   - Disable browser extensions temporarily
   - Try incognito mode

## Next Steps

After identifying the issue from console logs, you can:

1. **If backend issue**: Fix backend endpoint or service
2. **If frontend issue**: Update wallet hooks or components
3. **If wallet issue**: Check wallet extension settings
4. **If network issue**: Check firewall/proxy settings

---

**Status**: Enhanced logging added - Ready for debugging
**Date**: 2026-02-23
**Files Modified**:
- `frontend/lib/wallet/useSolanaWallet.ts`
- `frontend/lib/wallet/useEthereumWallet.ts`
