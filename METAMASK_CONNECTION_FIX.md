# MetaMask Connection Fix

## Issue
MetaMask extension doesn't open when clicking "Ethereum Wallets" button.

## Root Causes Identified

1. **Missing Error Handling**: The connection function wasn't handling errors properly
2. **No MetaMask Detection**: No check to verify if MetaMask is installed
3. **Async Connection**: The connect function needs to be awaited
4. **Wagmi Configuration**: The injected connector needed explicit MetaMask targeting

## Fixes Applied

### 1. Updated WalletSelector.tsx
Added comprehensive error handling and MetaMask detection:

```typescript
const handleEthereumConnect = async () => {
  try {
    // Find injected connector (MetaMask, Coinbase Wallet, etc.)
    const injectedConnector = connectors.find(c => c.id === 'injected');
    
    if (!injectedConnector) {
      alert('No Ethereum wallet detected. Please install MetaMask or another Ethereum wallet.');
      return;
    }

    // Check if ethereum provider exists
    if (typeof window !== 'undefined' && !(window as any).ethereum) {
      alert('MetaMask is not installed. Please install MetaMask extension to continue.');
      window.open('https://metamask.io/download/', '_blank');
      return;
    }

    setShowSelector(false);
    
    // Connect to the wallet
    await connect({ connector: injectedConnector });
  } catch (error) {
    console.error('Ethereum wallet connection error:', error);
    alert('Failed to connect to Ethereum wallet. Please try again.');
  }
};
```

### 2. Updated EthereumWalletProvider.tsx
Improved wagmi configuration with explicit MetaMask targeting:

```typescript
const config = createConfig({
  chains: [mainnet, sepolia],
  connectors: [
    injected({
      target: 'metaMask',  // Explicitly target MetaMask
    }),
    walletConnect({
      projectId: process.env.NEXT_PUBLIC_WALLETCONNECT_PROJECT_ID || 'demo-project-id',
    }),
  ],
  transports: {
    [mainnet.id]: http(),
    [sepolia.id]: http(),
  },
});
```

## Testing Steps

### 1. Verify MetaMask is Installed
- Open your browser (Chrome, Firefox, Edge, or Brave)
- Check if MetaMask extension icon appears in the toolbar
- If not installed, visit: https://metamask.io/download/

### 2. Test the Connection
1. Open the platform: http://localhost:3000
2. Click "Connect Wallet" button
3. Select "Ethereum Wallets"
4. MetaMask popup should appear
5. Click "Next" then "Connect" in MetaMask
6. Sign the authentication message when prompted

### 3. Verify Connection Status
- Check the navigation bar for wallet status
- Should show "Ethereum" label
- Should display shortened wallet address (e.g., `0x74...bEb`)
- Green dot indicator should appear

## Troubleshooting

### MetaMask Still Doesn't Open

#### Check 1: MetaMask is Unlocked
- Click the MetaMask extension icon
- Enter your password if locked
- Try connecting again

#### Check 2: Browser Console
- Press F12 to open Developer Tools
- Go to Console tab
- Look for error messages
- Share any errors you see

#### Check 3: MetaMask Permissions
- Click MetaMask extension icon
- Go to Settings → Connected Sites
- Check if localhost:3000 is listed
- If blocked, remove it and try again

#### Check 4: Clear Cache
```powershell
# Clear browser cache and localStorage
# In browser console (F12):
localStorage.clear();
# Then refresh the page (Ctrl+R)
```

#### Check 5: Try Different Browser
- Test in Chrome if using Firefox
- Test in Firefox if using Chrome
- MetaMask works best in Chrome-based browsers

### Alternative: Direct MetaMask Connection

If the wallet selector still doesn't work, you can connect directly:

1. Open browser console (F12)
2. Run this command:
```javascript
if (window.ethereum) {
  window.ethereum.request({ method: 'eth_requestAccounts' })
    .then(accounts => console.log('Connected:', accounts[0]))
    .catch(error => console.error('Error:', error));
} else {
  console.log('MetaMask not detected');
}
```

### Check MetaMask Installation

Run this in browser console:
```javascript
console.log('MetaMask installed:', typeof window.ethereum !== 'undefined');
console.log('MetaMask provider:', window.ethereum);
```

Expected output:
```
MetaMask installed: true
MetaMask provider: Proxy {isMetaMask: true, ...}
```

## Common Error Messages

### "No Ethereum wallet detected"
**Solution**: Install MetaMask extension from https://metamask.io/download/

### "Failed to connect to Ethereum wallet"
**Solution**: 
1. Unlock MetaMask
2. Refresh the page
3. Try connecting again

### "User rejected the request"
**Solution**: This is normal - you clicked "Cancel" in MetaMask. Just try connecting again and click "Connect" this time.

### "Already processing eth_requestAccounts"
**Solution**: 
1. Close any open MetaMask popups
2. Wait 5 seconds
3. Try connecting again

## Network Configuration

### Current Networks Supported
- Ethereum Mainnet
- Sepolia Testnet

### Switch Networks in MetaMask
1. Click MetaMask extension
2. Click network dropdown at top
3. Select "Ethereum Mainnet" or "Sepolia"
4. Try connecting again

## Advanced Debugging

### Enable Verbose Logging

Add this to your browser console:
```javascript
localStorage.setItem('debug', 'wagmi:*');
```

Then refresh and try connecting. Check console for detailed logs.

### Check Wagmi Connection State

In browser console:
```javascript
// This will show the current wagmi state
console.log('Wagmi config:', window.__WAGMI_CONFIG__);
```

### Manual Connection Test

```javascript
// Test if MetaMask responds
window.ethereum.request({ 
  method: 'eth_requestAccounts' 
}).then(accounts => {
  console.log('✅ MetaMask working!', accounts);
}).catch(error => {
  console.error('❌ MetaMask error:', error);
});
```

## Hot Reload Note

The frontend is running with Next.js hot reload, so changes are automatically applied. You don't need to restart the server - just refresh your browser.

## Still Having Issues?

### Collect Debug Information

1. **Browser**: Chrome/Firefox/Edge/Brave version?
2. **MetaMask Version**: Click MetaMask → Settings → About
3. **Console Errors**: Copy any red error messages from F12 console
4. **Network**: Check F12 → Network tab for failed requests

### Try These Steps

1. **Restart MetaMask**:
   - Click MetaMask extension
   - Settings → Advanced → Reset Account
   - (This clears connection cache, doesn't delete wallet)

2. **Restart Browser**:
   - Close all browser windows
   - Reopen and try again

3. **Test with Fresh Profile**:
   - Open browser in Incognito/Private mode
   - Install MetaMask in incognito
   - Test connection

## Success Indicators

When working correctly, you should see:

1. ✅ Click "Ethereum Wallets" → MetaMask popup appears immediately
2. ✅ Click "Connect" in MetaMask → Popup closes
3. ✅ Navigation bar shows "Ethereum" label
4. ✅ Wallet address displayed (e.g., `0x74...bEb`)
5. ✅ Green connection indicator visible
6. ✅ Console shows: "Connected to Ethereum wallet"

## Next Steps After Connection

Once connected successfully:

1. **Authenticate**: Sign the authentication message
2. **Complete KYC**: Navigate to Profile → Complete KYC
3. **Browse Assets**: Go to Assets page
4. **Make Purchases**: Select an asset and purchase with ETH

## Additional Resources

- [MetaMask Documentation](https://docs.metamask.io/)
- [Wagmi Documentation](https://wagmi.sh/)
- [Common MetaMask Issues](https://metamask.zendesk.com/hc/en-us)

---

**Last Updated**: February 1, 2026  
**Status**: Fixes Applied - Please Test
