# Wallet Connection Diagnostic

## Quick Diagnostic Steps

### Step 1: Is the frontend running?
Open your browser and go to: **http://localhost:3000**

- ✅ If you see the Co-Ownership Marketplace website → Frontend is running
- ❌ If you see "This site can't be reached" → Frontend is NOT running

**If frontend is NOT running:**
```powershell
cd frontend
npm run dev
```

Wait for it to say "Ready" and try again.

---

### Step 2: Do you have a wallet extension installed?

#### Check for Phantom (Solana):
1. Look at your browser toolbar (top right)
2. Do you see a purple ghost icon? → Phantom is installed
3. If not, install it: https://phantom.app/download

#### Check for MetaMask (Ethereum):
1. Look at your browser toolbar (top right)
2. Do you see an orange/red fox icon? → MetaMask is installed
3. If not, install it: https://metamask.io/download

**After installing, refresh the page!**

---

### Step 3: Is your wallet unlocked?

1. Click on the wallet extension icon (Phantom or MetaMask)
2. If it asks for a password → Enter your password to unlock
3. If you don't have a wallet yet → Create one first

---

### Step 4: Test wallet detection

1. Open browser console (Press F12)
2. Go to the "Console" tab
3. Type this and press Enter:

```javascript
console.log('Phantom:', window.phantom);
console.log('Solana:', window.solana);
console.log('Ethereum:', window.ethereum);
```

**Expected results:**
- If Phantom is installed: `Phantom: Object {...}`
- If MetaMask is installed: `Ethereum: Proxy {...}`
- If not installed: `undefined`

---

### Step 5: Try connecting

1. On the website, click **"Connect Wallet"** button (top right)
2. A modal should appear with two options
3. Click on **"Solana Wallets"** or **"Ethereum Wallets"**
4. Your wallet extension should show a popup

**What happens?**
- ✅ Wallet popup appears → Working correctly!
- ❌ Nothing happens → Check console for errors
- ❌ Error message → Share the error message

---

## Common Issues

### Issue: "Connect Wallet" button doesn't exist
**Cause:** You're not on the right page or frontend isn't running
**Fix:** Make sure you're on http://localhost:3000

### Issue: Modal doesn't open when clicking "Connect Wallet"
**Cause:** JavaScript error
**Fix:** 
1. Press F12 to open console
2. Look for red error messages
3. Share the error messages

### Issue: Modal opens but nothing happens when clicking wallet type
**Cause:** Wallet extension not detected
**Fix:**
1. Install the wallet extension
2. Refresh the page (F5)
3. Try again

### Issue: Wallet popup appears but immediately closes
**Cause:** Wallet is locked
**Fix:**
1. Click the wallet extension icon
2. Unlock your wallet
3. Try connecting again

---

## What to Share if Still Not Working

Please share:

1. **Screenshot** of the website (http://localhost:3000)
2. **Browser console logs** (F12 → Console tab → screenshot)
3. **Which wallet** you have installed (Phantom, MetaMask, both, or neither)
4. **What happens** when you click "Connect Wallet"

---

## Quick Test Commands

Run these in the browser console (F12) to diagnose:

```javascript
// 1. Check if wallets are detected
console.log('=== WALLET DETECTION ===');
console.log('Phantom:', typeof window.phantom !== 'undefined' ? 'DETECTED' : 'NOT FOUND');
console.log('Solana:', typeof window.solana !== 'undefined' ? 'DETECTED' : 'NOT FOUND');
console.log('Ethereum:', typeof window.ethereum !== 'undefined' ? 'DETECTED' : 'NOT FOUND');

// 2. Check if React is loaded
console.log('=== REACT ===');
console.log('React loaded:', typeof React !== 'undefined' ? 'YES' : 'NO');

// 3. Check for JavaScript errors
console.log('=== ERRORS ===');
console.log('Check above for any red error messages');
```

Copy and paste the output from these commands.
