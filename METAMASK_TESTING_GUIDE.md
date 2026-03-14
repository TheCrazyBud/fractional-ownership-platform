# MetaMask Integration - Testing Guide

## Quick Start

Your platform now supports both **Solana** and **Ethereum** wallets! Here's how to test the new MetaMask integration.

## Prerequisites

### Install MetaMask
1. Visit [metamask.io](https://metamask.io/)
2. Install the browser extension for Chrome, Firefox, or Brave
3. Create a new wallet or import an existing one
4. Make sure you have some test ETH on Sepolia testnet (optional, for testing transactions)

### Platform Status
- ✅ Backend running on http://localhost:8081
- ✅ Frontend running on http://localhost:3000
- ✅ Database populated with demo data

## Testing Steps

### 1. Test Ethereum Wallet Connection

1. **Open the Platform**
   - Navigate to http://localhost:3000
   - You should see the homepage

2. **Connect MetaMask**
   - Click the "Connect Wallet" button in the top right
   - A modal will appear with two options:
     - **Solana Wallets** (purple)
     - **Ethereum Wallets** (blue)
   - Click "Ethereum Wallets"

3. **Approve Connection**
   - MetaMask popup will appear
   - Click "Next" then "Connect"
   - Your wallet is now connected!

4. **Sign Authentication Message**
   - Another MetaMask popup will appear
   - This is to authenticate your wallet with the platform
   - Click "Sign"
   - You should see a green success notification

5. **Verify Connection**
   - Look at the navigation bar
   - You should see:
     - Green dot indicator
     - "Ethereum" label
     - Your wallet address (shortened): `0x74...bEb`
     - KYC status badge (if applicable)

### 2. Test Solana Wallet Connection

1. **Disconnect Ethereum Wallet**
   - Click "Disconnect" in the navigation bar
   - Your wallet will be disconnected

2. **Install Phantom** (if not already installed)
   - Visit [phantom.app](https://phantom.app/)
   - Install the browser extension
   - Create or import a Solana wallet

3. **Connect Phantom**
   - Click "Connect Wallet"
   - Select "Solana Wallets"
   - Choose "Phantom" from the list
   - Approve connection
   - Sign authentication message

4. **Verify Connection**
   - Navigation bar should show:
     - Green dot indicator
     - "Solana" label
     - Your Solana address (shortened)

### 3. Test Wallet Switching

1. **Switch from Solana to Ethereum**
   - Click "Disconnect"
   - Click "Connect Wallet"
   - Choose "Ethereum Wallets"
   - Connect and authenticate

2. **Switch from Ethereum to Solana**
   - Click "Disconnect"
   - Click "Connect Wallet"
   - Choose "Solana Wallets"
   - Connect and authenticate

### 4. Test Platform Features

With either wallet connected, test these features:

#### Browse Assets
- Navigate to "Assets" page
- View available properties
- Check asset details

#### View Portfolio
- Navigate to "Portfolio" page
- See your owned assets (if any)
- Check ownership percentages

#### Governance
- Navigate to "Governance" page
- View active proposals
- Vote on proposals (if you own assets)

#### Secondary Market
- Navigate to "Market" page
- View sell orders
- Create buy/sell orders

## Expected Behavior

### Wallet Connection Status

**Connecting:**
```
🔄 Connecting Ethereum wallet...
   Please approve the connection in your wallet
```

**Authenticating:**
```
🔄 Authenticating...
   Please sign the message in your Ethereum wallet
```

**Connected:**
```
✅ Ethereum wallet connected!
   You're ready to use the platform
```

**Error:**
```
❌ Authentication failed
   [Error message]
   [Try again button]
```

### Navigation Bar Display

**Ethereum Connected:**
```
[Green dot] Ethereum 0x74...bEb [KYC Badge] [Disconnect]
```

**Solana Connected:**
```
[Green dot] Solana 7Eq...eK [KYC Badge] [Disconnect]
```

## Troubleshooting

### MetaMask Not Detected

**Problem:** "Wallet not connected" error
**Solution:**
1. Ensure MetaMask extension is installed
2. Refresh the page
3. Check that MetaMask is unlocked
4. Try clicking the MetaMask icon to open it

### Connection Fails

**Problem:** Connection popup doesn't appear
**Solution:**
1. Check if MetaMask popup is blocked by browser
2. Click the MetaMask extension icon manually
3. Approve any pending connection requests
4. Try disconnecting and reconnecting

### Authentication Fails

**Problem:** "Authentication failed" message
**Solution:**
1. Make sure you clicked "Sign" in MetaMask
2. Don't reject the signature request
3. Check browser console for errors (F12)
4. Try disconnecting and reconnecting

### Wrong Network

**Problem:** MetaMask is on wrong network
**Solution:**
1. Open MetaMask
2. Click the network dropdown at the top
3. Select "Ethereum Mainnet" or "Sepolia"
4. Reconnect wallet

### Wallet Doesn't Show in Navigation

**Problem:** Connected but not showing in nav bar
**Solution:**
1. Refresh the page
2. Check browser console for errors
3. Clear localStorage and reconnect
4. Try a different browser

## Testing Checklist

Use this checklist to verify all functionality:

### Ethereum Wallet
- [ ] MetaMask connection works
- [ ] Authentication message signing works
- [ ] Wallet address displays correctly
- [ ] "Ethereum" label shows in navigation
- [ ] Disconnect works properly
- [ ] Reconnection works after disconnect
- [ ] Page refresh maintains connection

### Solana Wallet
- [ ] Phantom connection works
- [ ] Authentication message signing works
- [ ] Wallet address displays correctly
- [ ] "Solana" label shows in navigation
- [ ] Disconnect works properly
- [ ] Reconnection works after disconnect

### Wallet Switching
- [ ] Can switch from Ethereum to Solana
- [ ] Can switch from Solana to Ethereum
- [ ] Previous wallet disconnects properly
- [ ] New wallet authenticates correctly
- [ ] No token conflicts between wallets

### Platform Features
- [ ] Can browse assets with Ethereum wallet
- [ ] Can browse assets with Solana wallet
- [ ] Can view portfolio with either wallet
- [ ] Can access governance with either wallet
- [ ] Can access market with either wallet

## Demo Scenario

Here's a complete test scenario to run through:

1. **Start Fresh**
   - Clear browser localStorage
   - Refresh the page
   - Verify no wallet is connected

2. **Connect Ethereum**
   - Click "Connect Wallet"
   - Choose "Ethereum Wallets"
   - Approve in MetaMask
   - Sign authentication message
   - Verify green success notification

3. **Browse Platform**
   - Navigate to Assets page
   - View asset details
   - Check that wallet address shows in nav

4. **Switch to Solana**
   - Click "Disconnect"
   - Click "Connect Wallet"
   - Choose "Solana Wallets"
   - Connect Phantom
   - Sign authentication message

5. **Test Persistence**
   - Refresh the page
   - Verify wallet stays connected
   - Verify authentication persists

6. **Final Disconnect**
   - Click "Disconnect"
   - Verify wallet disconnects
   - Verify "Connect Wallet" button appears

## Browser Console

To check for errors:
1. Press F12 to open Developer Tools
2. Click "Console" tab
3. Look for any red error messages
4. Share errors if you encounter issues

## Success Criteria

✅ MetaMask connects successfully
✅ Authentication message signs correctly
✅ Wallet address displays in navigation
✅ Wallet type indicator shows correctly
✅ Can disconnect and reconnect
✅ Can switch between wallet types
✅ Platform features work with both wallets
✅ No console errors during connection
✅ Connection persists after page refresh

## Next Steps

After testing:
1. Report any issues or bugs
2. Test with real transactions (if on testnet)
3. Try different browsers
4. Test on mobile devices (if applicable)
5. Provide feedback on user experience

## Support

If you encounter issues:
1. Check this troubleshooting guide
2. Review browser console errors
3. Try with a fresh browser profile
4. Test with different wallet extensions
5. Document the issue with screenshots

---

**Happy Testing!** 🚀

The platform now supports both Solana and Ethereum ecosystems, giving users the flexibility to choose their preferred blockchain.
