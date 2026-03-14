# MetaMask Connection Test Checklist

## Pre-Test Setup

- [ ] MetaMask extension installed
- [ ] MetaMask wallet created
- [ ] MetaMask unlocked (not showing lock screen)
- [ ] Browser: Chrome, Firefox, Edge, or Brave
- [ ] Platform running at http://localhost:3000

---

## Test 1: Basic Connection

### Steps
1. [ ] Open http://localhost:3000
2. [ ] Click "Connect Wallet" button (top-right)
3. [ ] Modal appears with two wallet options
4. [ ] Click "Ethereum Wallets" (blue card)

### Expected Result
- [ ] MetaMask popup opens immediately
- [ ] Shows "Connect with MetaMask" or similar
- [ ] Lists your Ethereum accounts

### If MetaMask Doesn't Open
- [ ] Check browser console (F12) for errors
- [ ] Verify MetaMask is unlocked
- [ ] Try refreshing the page
- [ ] See troubleshooting section below

---

## Test 2: Approve Connection

### Steps
1. [ ] In MetaMask popup, click "Next"
2. [ ] Click "Connect"
3. [ ] Popup closes

### Expected Result
- [ ] Navigation bar updates
- [ ] Shows "Ethereum" label
- [ ] Shows wallet address (e.g., `0x74...bEb`)
- [ ] Green dot indicator appears

---

## Test 3: Authentication

### Steps
1. [ ] After connection, MetaMask opens again
2. [ ] Shows "Sign message" request
3. [ ] Message includes wallet address and timestamp
4. [ ] Click "Sign"

### Expected Result
- [ ] Signature successful
- [ ] User authenticated
- [ ] Can access protected features

---

## Test 4: Disconnect

### Steps
1. [ ] Click wallet address in navigation
2. [ ] Click "Disconnect" button
3. [ ] Confirm disconnection

### Expected Result
- [ ] Wallet disconnected
- [ ] Navigation shows "Connect Wallet" button again
- [ ] Can reconnect if needed

---

## Test 5: Reconnection

### Steps
1. [ ] Click "Connect Wallet" again
2. [ ] Select "Ethereum Wallets"
3. [ ] MetaMask opens
4. [ ] Approve connection

### Expected Result
- [ ] Connects successfully
- [ ] Same wallet address as before
- [ ] Authentication works

---

## Browser Console Checks

### Open Console (F12)

#### Check 1: MetaMask Detection
```javascript
console.log('MetaMask installed:', typeof window.ethereum !== 'undefined');
```
**Expected**: `MetaMask installed: true`

#### Check 2: Ethereum Provider
```javascript
console.log('Provider:', window.ethereum);
```
**Expected**: Object with `isMetaMask: true`

#### Check 3: Manual Connection
```javascript
window.ethereum.request({ method: 'eth_requestAccounts' })
  .then(accounts => console.log('✅ Accounts:', accounts))
  .catch(error => console.error('❌ Error:', error));
```
**Expected**: Array of account addresses

---

## Common Issues & Solutions

### Issue 1: "MetaMask is not installed"
**Solution**: 
- Install from https://metamask.io/download/
- Refresh browser after installation
- Try again

### Issue 2: MetaMask popup doesn't appear
**Solutions**:
- [ ] Check if MetaMask is unlocked
- [ ] Look for popup blocker notification
- [ ] Allow popups for localhost:3000
- [ ] Try clicking MetaMask extension icon manually

### Issue 3: "User rejected the request"
**Solution**:
- This is normal - you clicked "Cancel"
- Just try connecting again
- Click "Connect" this time

### Issue 4: Connection works but authentication fails
**Solutions**:
- [ ] Check backend is running (http://localhost:8081/health)
- [ ] Verify network connection
- [ ] Check browser console for API errors
- [ ] Try signing the message again

### Issue 5: Wrong network
**Solution**:
- [ ] Click MetaMask extension
- [ ] Click network dropdown at top
- [ ] Select "Ethereum Mainnet" or "Sepolia"
- [ ] Try connecting again

---

## Advanced Debugging

### Enable Wagmi Debug Logs
```javascript
localStorage.setItem('debug', 'wagmi:*');
// Refresh page
```

### Check Wagmi State
```javascript
// In browser console
console.log('Connectors:', window.__WAGMI_CONNECTORS__);
```

### Test Direct MetaMask Call
```javascript
if (window.ethereum) {
  window.ethereum.request({ 
    method: 'eth_requestAccounts' 
  }).then(accounts => {
    console.log('✅ MetaMask working!');
    console.log('Accounts:', accounts);
  }).catch(error => {
    console.error('❌ MetaMask error:', error);
  });
} else {
  console.error('❌ MetaMask not detected');
}
```

---

## Network Tab Checks

### Open Network Tab (F12 → Network)

#### Check 1: API Calls
- [ ] Look for calls to `localhost:8081`
- [ ] Check for `/api/auth/wallet` endpoint
- [ ] Verify response status (should be 200)

#### Check 2: WebSocket
- [ ] Look for WS connections
- [ ] Should show connected status

---

## Success Indicators

### Visual Indicators
- ✅ Green dot next to wallet address
- ✅ "Ethereum" label visible
- ✅ Shortened address displayed
- ✅ No error messages in console

### Functional Indicators
- ✅ Can navigate to Profile page
- ✅ Can browse Assets page
- ✅ Can view Governance proposals
- ✅ Can access Portfolio dashboard

---

## Test Results

### Test Summary
- [ ] Test 1: Basic Connection - PASS / FAIL
- [ ] Test 2: Approve Connection - PASS / FAIL
- [ ] Test 3: Authentication - PASS / FAIL
- [ ] Test 4: Disconnect - PASS / FAIL
- [ ] Test 5: Reconnection - PASS / FAIL

### Notes
```
[Add any observations or issues here]




```

---

## Next Steps After Successful Connection

1. [ ] Complete KYC verification
   - Navigate to Profile
   - Click "Complete KYC"
   - Follow verification steps

2. [ ] Browse Assets
   - Go to Assets page
   - Search and filter
   - View asset details

3. [ ] Test Purchase Flow
   - Select an asset
   - Click "Purchase"
   - Complete transaction with ETH

4. [ ] Test Governance
   - Go to Governance page
   - View proposals
   - Cast votes

5. [ ] Check Portfolio
   - View owned assets
   - Check performance metrics
   - Review income tracking

---

## Reporting Issues

If tests fail, collect this information:

### System Info
- **Browser**: [Chrome/Firefox/Edge/Brave]
- **Browser Version**: [e.g., Chrome 120.0.6099.109]
- **MetaMask Version**: [Check in MetaMask → Settings → About]
- **Operating System**: [Windows/Mac/Linux]

### Error Details
- **Console Errors**: [Copy from F12 console]
- **Network Errors**: [From F12 Network tab]
- **MetaMask Errors**: [Any error messages in MetaMask]

### Steps to Reproduce
1. [What you did]
2. [What happened]
3. [What you expected]

---

## Quick Reference

### URLs
- **Frontend**: http://localhost:3000
- **Backend**: http://localhost:8081
- **Health Check**: http://localhost:8081/health

### Keyboard Shortcuts
- **Open Console**: F12 or Ctrl+Shift+I
- **Refresh Page**: F5 or Ctrl+R
- **Hard Refresh**: Ctrl+Shift+R
- **Clear Cache**: Ctrl+Shift+Delete

### MetaMask Shortcuts
- **Open MetaMask**: Click extension icon
- **Switch Network**: Click network dropdown
- **View Account**: Click account icon
- **Settings**: Click menu → Settings

---

**Test Date**: _____________  
**Tester**: _____________  
**Result**: ✅ PASS / ❌ FAIL  

---

**Good luck with testing!** 🚀

If you encounter any issues, refer to:
- `METAMASK_CONNECTION_FIX.md` - Detailed troubleshooting
- `METAMASK_FIX_SUMMARY.md` - Quick reference
- `METAMASK_TESTING_GUIDE.md` - Complete testing guide
