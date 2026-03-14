# Wallet Popup Troubleshooting Guide

## Issue
Not getting wallet popups when trying to connect.

## Step-by-Step Troubleshooting

### 1. Check if Frontend is Running
Open your browser and go to: `http://localhost:3000`

You should see the Co-Ownership Marketplace homepage.

### 2. Check Browser Console
1. Press F12 to open Developer Tools
2. Go to the "Console" tab
3. Look for any errors (red text)
4. Share any errors you see

### 3. Check if Wallet Extensions are Installed

#### For Solana:
- **Phantom**: Check if you have the Phantom extension installed
  - Look for the Phantom icon in your browser toolbar
  - If not installed: https://phantom.app/download
  
- **Solflare**: Alternative Solana wallet
  - https://solflare.com/download

#### For Ethereum:
- **MetaMask**: Check if you have MetaMask installed
  - Look for the MetaMask fox icon in your browser toolbar
  - If not installed: https://metamask.io/download/

### 4. Test Wallet Connection Flow

#### Step 1: Click "Connect Wallet" Button
- Location: Top right corner of the page
- Should open a modal with two options:
  - Solana Wallets
  - Ethereum Wallets

#### Step 2: Select Wallet Type
- Click on "Solana Wallets" or "Ethereum Wallets"
- This should trigger your wallet extension popup

#### Step 3: Approve in Wallet
- Your wallet extension should show a popup asking to connect
- Click "Connect" or "Approve" in the wallet popup

### 5. Common Issues and Solutions

#### Issue: "Connect Wallet" button doesn't do anything
**Solution:**
1. Check browser console for errors
2. Try refreshing the page (F5)
3. Make sure JavaScript is enabled in your browser

#### Issue: Modal opens but clicking wallet type doesn't trigger popup
**Solution:**
1. Check if wallet extension is installed
2. Check browser console for errors like:
   - "No Ethereum wallet detected"
   - "Connector not found"
3. Try disabling and re-enabling the wallet extension
4. Restart your browser

#### Issue: Wallet popup appears but immediately closes
**Solution:**
1. Check if the wallet extension is locked
2. Unlock your wallet extension first
3. Try connecting again

#### Issue: "Wallet detected" doesn't show in the modal
**Solution:**
1. The wallet extension might be loading slowly
2. Wait a few seconds and check again
3. Refresh the page and try again
4. The extension might not be properly installed

### 6. Verify Wallet Extension is Working

#### For Phantom (Solana):
1. Click the Phantom extension icon in your browser
2. It should open the Phantom wallet interface
3. If it asks you to create/import a wallet, do that first
4. Make sure the wallet is unlocked

#### For MetaMask (Ethereum):
1. Click the MetaMask extension icon in your browser
2. It should open the MetaMask wallet interface
3. If it asks you to create/import a wallet, do that first
4. Make sure the wallet is unlocked

### 7. Check Console Logs

When you click "Connect Wallet", you should see logs like:
```
Ethereum wallet detected: true window.ethereum: [object]
Solana wallet detected: true
Available wagmi connectors: [...]
```

If you see:
```
Ethereum wallet detected: false
Solana wallet detected: false
```

This means the wallet extensions are not detected by the browser.

### 8. Browser Compatibility

Make sure you're using a supported browser:
- Chrome (recommended)
- Firefox
- Brave
- Edge

Safari has limited wallet extension support.

### 9. Extension Permissions

Make sure the wallet extension has permission to run on localhost:
1. Right-click the extension icon
2. Select "Manage Extension" or "Extension Settings"
3. Look for "Site Access" or "Permissions"
4. Make sure it's allowed on "localhost" or "all sites"

### 10. Test with Browser Console Commands

Open browser console (F12) and run:

```javascript
// Check for Ethereum wallet
console.log('Ethereum:', window.ethereum);

// Check for Solana wallet
console.log('Solana:', window.solana);
console.log('Phantom:', window.phantom);
```

If these return `undefined`, the wallet extensions are not loaded.

## Quick Fix Checklist

- [ ] Frontend is running on http://localhost:3000
- [ ] Wallet extension is installed (Phantom or MetaMask)
- [ ] Wallet extension is unlocked
- [ ] Browser console shows no errors
- [ ] "Connect Wallet" button is visible
- [ ] Clicking button opens the wallet selection modal
- [ ] Wallet is detected (shows "✓ Wallet detected")
- [ ] Clicking wallet type triggers extension popup

## Still Not Working?

If you've tried all the above and still not getting popups, please share:

1. **Browser console logs** - Copy all logs from the console
2. **Which browser** you're using (Chrome, Firefox, etc.)
3. **Which wallet** you're trying to connect (Phantom, MetaMask, etc.)
4. **What happens** when you click "Connect Wallet"
5. **Any error messages** you see

## Manual Test

Try this manual test to verify the wallet extension is working:

### For Phantom:
1. Go to https://phantom.app/
2. Click "Connect" on their website
3. If Phantom popup appears, the extension is working
4. If it works there but not on our site, there's a frontend issue

### For MetaMask:
1. Go to https://metamask.io/
2. Try connecting on their website
3. If MetaMask popup appears, the extension is working
4. If it works there but not on our site, there's a frontend issue
