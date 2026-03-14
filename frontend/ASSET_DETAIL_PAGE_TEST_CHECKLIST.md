# Asset Detail Page - Test Checklist

## Pre-Testing Setup
- [ ] Backend API is running on `http://localhost:8080`
- [ ] At least one asset exists in the database
- [ ] Frontend development server is running (`npm run dev`)
- [ ] Wallet extension is installed (Phantom, Solflare, etc.)

## Navigation Tests

### From Assets List Page
- [ ] Click on an asset card from `/assets` page
- [ ] Verify navigation to `/assets/[id]` page
- [ ] Verify URL contains correct asset ID
- [ ] Verify page loads without errors

### Breadcrumb Navigation
- [ ] Click "Home" in breadcrumb → navigates to `/`
- [ ] Click "Assets" in breadcrumb → navigates to `/assets`
- [ ] Current page shows asset title (not clickable)

### Direct URL Access
- [ ] Navigate directly to `/assets/[valid-id]` → page loads
- [ ] Navigate to `/assets/invalid-id` → shows 404 error
- [ ] Navigate to `/assets/` (no ID) → shows 404 or redirects

## Display Tests

### Asset Information
- [ ] Asset title displays correctly
- [ ] Asset description displays correctly
- [ ] Asset type badge shows correct type
- [ ] Location displays with icon (city, state, country)
- [ ] All text is readable and properly formatted

### Metadata Grid
- [ ] Total Valuation displays with USD formatting
- [ ] Price per Fraction displays correctly
- [ ] Total Fractions count is accurate
- [ ] Listing Date displays in readable format
- [ ] All metadata cards have proper styling

### Image Gallery
- [ ] Main image displays (or gradient fallback)
- [ ] Thumbnail gallery shows all images
- [ ] Clicking thumbnail changes main image
- [ ] Selected thumbnail has blue border
- [ ] Images are responsive on mobile

### Verification Status
- [ ] Verification badge displays with correct color
- [ ] Status icon shows correctly (⏳, 🔄, ✓, ✗)
- [ ] Status text matches verification state
- [ ] Badge is prominent and easy to see

### Ownership Distribution
- [ ] Progress bar shows correct sold percentage
- [ ] Available percentage displays correctly
- [ ] Percentages add up to 100%
- [ ] Co-owners list displays (if any)
- [ ] Wallet addresses are shortened properly
- [ ] Fraction counts are accurate

### Contract Information
- [ ] Contract address displays (if available)
- [ ] Address is shortened for readability
- [ ] Copy button works and shows confirmation
- [ ] Copied address is complete (not shortened)

## Purchase Card Tests

### Availability Display
- [ ] Available fractions count is correct
- [ ] Total fractions context displays
- [ ] Price per fraction is accurate
- [ ] All numbers are properly formatted

### Purchase Button - Not Connected
- [ ] Button shows "Purchase Fractions"
- [ ] Clicking shows "Please connect wallet" alert
- [ ] Button is enabled (not grayed out)

### Purchase Button - Connected, No KYC
- [ ] Connect wallet first
- [ ] KYC warning displays above button
- [ ] Warning shows "KYC Required" message
- [ ] Warning has yellow background
- [ ] Button is hidden or disabled

### Purchase Button - Connected, KYC Approved
- [ ] Connect wallet and complete KYC
- [ ] Button shows "Purchase Fractions"
- [ ] Button is blue and enabled
- [ ] Clicking opens purchase modal
- [ ] Modal shows placeholder message

### Purchase Button - Sold Out
- [ ] Test with asset where availableFractions = 0
- [ ] Button shows "Sold Out"
- [ ] Button is grayed out and disabled
- [ ] Button cannot be clicked

### Additional Features
- [ ] Security badges display correctly
- [ ] Legal structure section shows SPV info
- [ ] All icons render properly
- [ ] Sticky sidebar works on desktop

## Responsive Design Tests

### Mobile (< 768px)
- [ ] Single column layout
- [ ] Images stack vertically
- [ ] Purchase card appears below content
- [ ] All text is readable
- [ ] Buttons are touch-friendly
- [ ] No horizontal scrolling

### Tablet (768px - 1024px)
- [ ] Layout adjusts appropriately
- [ ] Images and content are balanced
- [ ] Purchase card positioning is good
- [ ] Touch targets are adequate

### Desktop (> 1024px)
- [ ] Two-column layout (2/3 + 1/3)
- [ ] Purchase card is sticky on scroll
- [ ] Images display at good size
- [ ] All content is easily readable
- [ ] Hover effects work on interactive elements

## Loading and Error States

### Loading State
- [ ] Navigate to asset detail page
- [ ] Loading spinner displays
- [ ] "Loading asset details..." message shows
- [ ] Page is centered and styled properly

### Error State - Network Error
- [ ] Disconnect network or stop backend
- [ ] Navigate to asset page
- [ ] Error message displays
- [ ] "Back to Assets" button works
- [ ] Error is user-friendly

### Error State - Asset Not Found
- [ ] Navigate to `/assets/nonexistent-id`
- [ ] 404 message displays
- [ ] Sad emoji shows
- [ ] "Back to Assets" button works

## Interaction Tests

### Image Gallery
- [ ] Click each thumbnail
- [ ] Main image changes correctly
- [ ] Selected thumbnail highlights
- [ ] Smooth transitions

### Copy to Clipboard
- [ ] Click "Copy" on contract address
- [ ] Alert shows "Address copied"
- [ ] Paste clipboard → full address appears
- [ ] Works on different browsers

### Purchase Modal
- [ ] Click "Purchase Fractions" (when allowed)
- [ ] Modal opens with overlay
- [ ] Modal is centered
- [ ] Click X button → modal closes
- [ ] Click "Close" button → modal closes
- [ ] Click outside modal → modal closes (if implemented)

### KYC Guard
- [ ] Without KYC → shows warning
- [ ] Click "Start Verification" → KYC modal opens
- [ ] Complete KYC → purchase button appears
- [ ] KYC status badge updates

## Browser Compatibility

### Chrome/Edge
- [ ] All features work
- [ ] Styling is correct
- [ ] No console errors

### Firefox
- [ ] All features work
- [ ] Styling is correct
- [ ] No console errors

### Safari
- [ ] All features work
- [ ] Styling is correct
- [ ] No console errors

## Performance Tests

### Page Load
- [ ] Page loads in < 2 seconds
- [ ] Images load progressively
- [ ] No layout shift during load
- [ ] Smooth transitions

### Interactions
- [ ] Button clicks are responsive
- [ ] Image switching is smooth
- [ ] Modal opens/closes smoothly
- [ ] No lag or stuttering

## Accessibility Tests

### Keyboard Navigation
- [ ] Tab through all interactive elements
- [ ] Focus indicators are visible
- [ ] Enter/Space activates buttons
- [ ] Escape closes modal

### Screen Reader
- [ ] Images have alt text
- [ ] Buttons have descriptive labels
- [ ] Status messages are announced
- [ ] Navigation is logical

## Data Validation Tests

### Different Asset Types
- [ ] Real Estate asset displays correctly
- [ ] Vehicle asset displays correctly
- [ ] Art asset displays correctly
- [ ] Other types display correctly

### Different Verification Statuses
- [ ] Pending status shows yellow badge
- [ ] In Progress shows blue badge
- [ ] Verified shows green badge
- [ ] Rejected shows red badge

### Edge Cases
- [ ] Asset with 0 available fractions
- [ ] Asset with 100% available fractions
- [ ] Asset with very long description
- [ ] Asset with missing optional fields
- [ ] Asset with no contract address

## Integration Tests

### API Integration
- [ ] Asset data fetches correctly
- [ ] Error responses handled properly
- [ ] Loading states work correctly
- [ ] Data updates reflect immediately

### Wallet Integration
- [ ] Wallet connection status detected
- [ ] Wallet address used for KYC check
- [ ] Disconnect wallet → purchase disabled

### KYC Integration
- [ ] KYC status fetched correctly
- [ ] KYC guard works as expected
- [ ] Status updates after verification

## Security Tests

### Authentication
- [ ] Unauthenticated users can view page
- [ ] Purchase requires authentication
- [ ] No sensitive data exposed

### Authorization
- [ ] KYC required for purchase
- [ ] Cannot bypass KYC check
- [ ] Proper error messages

## Console and Network Tests

### Console Errors
- [ ] No JavaScript errors
- [ ] No React warnings
- [ ] No TypeScript errors
- [ ] No missing dependencies

### Network Requests
- [ ] Asset fetch request succeeds
- [ ] Proper error handling for failed requests
- [ ] No unnecessary duplicate requests
- [ ] Proper request headers

## Final Checks

### Code Quality
- [ ] No TypeScript errors
- [ ] No linting warnings
- [ ] Code is properly formatted
- [ ] Comments are clear

### Documentation
- [ ] Implementation document created
- [ ] Test checklist completed
- [ ] Known issues documented
- [ ] Future enhancements listed

## Known Issues / Limitations
- Purchase modal is placeholder (Task 18.6)
- Ownership distribution uses mock data
- Images use placeholder URLs
- Document section is placeholder
- SPV details are static

## Test Results Summary

**Date Tested**: _____________
**Tested By**: _____________
**Browser**: _____________
**Device**: _____________

**Total Tests**: _____
**Passed**: _____
**Failed**: _____
**Skipped**: _____

**Overall Status**: ☐ PASS ☐ FAIL ☐ NEEDS WORK

**Notes**:
_____________________________________________
_____________________________________________
_____________________________________________
