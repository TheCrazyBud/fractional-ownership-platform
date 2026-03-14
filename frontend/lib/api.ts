// API client configuration and utilities

const API_URL = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8083/api';

export class ApiError extends Error {
  constructor(
    message: string,
    public status: number,
    public data?: any
  ) {
    super(message);
    this.name = 'ApiError';
  }
}

async function fetchApi<T>(
  endpoint: string,
  options: RequestInit = {}
): Promise<T> {
  const url = `${API_URL}${endpoint}`;
  
  console.log(`[API] ${options.method || 'GET'} ${url}`);
  
  const headers: Record<string, string> = {
    'Content-Type': 'application/json',
  };

  // Add existing headers
  if (options.headers) {
    const existingHeaders = new Headers(options.headers);
    existingHeaders.forEach((value, key) => {
      headers[key] = value;
    });
  }

  // Auth token disabled for now
  // if (typeof window !== 'undefined') {
  //   const token = localStorage.getItem('auth_token');
  //   if (token) {
  //     headers['Authorization'] = `Bearer ${token}`;
  //     console.log('[API] Auth token found and added to request');
  //   } else {
  //     console.log('[API] No auth token found in localStorage');
  //   }
  // }

  try {
    const response = await fetch(url, {
      ...options,
      headers,
    });

    console.log(`[API] Response status: ${response.status} ${response.statusText}`);

    if (!response.ok) {
      const errorData = await response.json().catch(() => ({}));
      console.error('[API] Error response:', errorData);
      throw new ApiError(
        errorData.message || `HTTP ${response.status}: ${response.statusText}`,
        response.status,
        errorData
      );
    }

    const data = await response.json();
    console.log('[API] Success response:', data);
    return data;
  } catch (error) {
    // Handle network errors
    if (error instanceof ApiError) {
      throw error;
    }
    
    console.error('[API] Network error:', error);
    throw new ApiError(
      `Network error: ${error instanceof Error ? error.message : 'Failed to connect to server'}`,
      0,
      { originalError: error }
    );
  }
}

// Asset API
export const assetApi = {
  getAll: (filters?: Record<string, any>): Promise<any> => {
    const params = new URLSearchParams(filters);
    return fetchApi(`/assets?${params}`);
  },
  
  getById: (id: string) => {
    return fetchApi(`/assets/${id}`);
  },
  
  create: (data: any) => {
    return fetchApi('/assets', {
      method: 'POST',
      body: JSON.stringify(data),
    });
  },
};

// Auth API
export const authApi = {
  authenticateWallet: (data: {
    walletAddress: string;
    message: string;
    signature: string;
  }) => {
    return fetchApi('/auth/wallet', {
      method: 'POST',
      body: JSON.stringify(data),
    });
  },
  
  verifyToken: () => {
    return fetchApi('/auth/verify');
  },
  
  logout: () => {
    return fetchApi('/auth/logout', {
      method: 'POST',
    });
  },
};

// User API
export const userApi = {
  register: (data: { email: string; walletAddress: string; walletSignature: string }) => {
    return fetchApi('/users/register', {
      method: 'POST',
      body: JSON.stringify(data),
    });
  },
  
  getProfile: (userId: string) => {
    return fetchApi(`/users/${userId}`);
  },
  
  getPortfolio: (userId: string) => {
    return fetchApi(`/users/${userId}/portfolio`);
  },
};

// Payment API
export const paymentApi = {
  generatePaymentAddress: (data: {
    assetId: string;
    fractionCount: number;
    paymentChain: string;
    buyerAddress: string;
  }): Promise<any> => {
    return fetchApi('/payments/generate', {
      method: 'POST',
      body: JSON.stringify(data),
    });
  },
  
  getPaymentStatus: (paymentId: string): Promise<any> => {
    return fetchApi(`/payments/${paymentId}`);
  },
};

// Governance API
export const governanceApi = {
  getProposals: (assetId?: string): Promise<any> => {
    const params = assetId ? `?assetId=${assetId}` : '';
    return fetchApi(`/proposals${params}`);
  },
  
  getProposal: (proposalId: string) => {
    return fetchApi(`/proposals/${proposalId}`);
  },
  
  createProposal: (data: any) => {
    return fetchApi('/proposals', {
      method: 'POST',
      body: JSON.stringify(data),
    });
  },
  
  vote: (proposalId: string, data: { support: boolean; signature: string }) => {
    return fetchApi(`/proposals/${proposalId}/vote`, {
      method: 'POST',
      body: JSON.stringify(data),
    });
  },
  
  getVotes: (proposalId: string) => {
    return fetchApi(`/proposals/${proposalId}/votes`);
  },
  
  getVotingPower: (proposalId: string, voterAddress: string) => {
    return fetchApi(`/proposals/${proposalId}/voting-power?voter_address=${voterAddress}`);
  },
};

// Market API
export const marketApi = {
  getOrders: (filters?: Record<string, any>): Promise<any> => {
    const params = new URLSearchParams(filters);
    return fetchApi(`/market/orders?${params}`);
  },
  
  getOrderBook: (assetId: string): Promise<any> => {
    return fetchApi(`/market/orderbook/${assetId}`);
  },
  
  getOrder: (orderId: string): Promise<any> => {
    return fetchApi(`/market/orders/${orderId}`);
  },
  
  createSellOrder: (data: any): Promise<any> => {
    return fetchApi('/market/orders', {
      method: 'POST',
      body: JSON.stringify(data),
    });
  },
  
  cancelOrder: (orderId: string): Promise<any> => {
    return fetchApi(`/market/orders/${orderId}/cancel`, {
      method: 'POST',
    });
  },
  
  fillBuyOrder: (orderId: string, data: any): Promise<any> => {
    return fetchApi(`/market/orders/${orderId}/buy`, {
      method: 'POST',
      body: JSON.stringify(data),
    });
  },
  
  getTrades: (filters?: Record<string, any>): Promise<any> => {
    const params = new URLSearchParams(filters);
    return fetchApi(`/market/trades?${params}`);
  },
  
  getUserOrders: (userAddress: string): Promise<any> => {
    return fetchApi(`/market/orders/user/${userAddress}`);
  },
};

// Compliance API
export const complianceApi = {
  initiateKYC: (data: { user_id: string; level_name?: string }) => {
    return fetchApi('/compliance/kyc/initiate', {
      method: 'POST',
      body: JSON.stringify(data),
    });
  },
  
  getKYCStatus: (userId: string) => {
    return fetchApi(`/compliance/kyc/status/${userId}`);
  },
  
  getKYCRecords: (userId: string) => {
    return fetchApi(`/compliance/kyc/records/${userId}`);
  },
  
  getAMLRecords: (userId: string) => {
    return fetchApi(`/compliance/aml/records/${userId}`);
  },
  
  getSanctionsStatus: (userId: string) => {
    return fetchApi(`/compliance/sanctions/status/${userId}`);
  },
  
  getEligibility: (userId: string) => {
    return fetchApi(`/compliance/eligibility/${userId}`);
  },
};

// Booking API
export const bookingApi = {
  getUserBookings: () => {
    return fetchApi('/users/me/bookings');
  },
  
  getAssetBookings: (assetId: string) => {
    return fetchApi(`/assets/${assetId}/bookings`);
  },
  
  createBooking: (assetId: string, data: any) => {
    return fetchApi(`/assets/${assetId}/bookings`, {
      method: 'POST',
      body: JSON.stringify(data),
    });
  },
  
  cancelBooking: (bookingId: string, reason: string) => {
    return fetchApi(`/bookings/${bookingId}`, {
      method: 'DELETE',
      body: JSON.stringify({ reason }),
    });
  },
};

// Revenue API
export const revenueApi = {
  getAssetRevenue: (assetId: string) => {
    return fetchApi(`/assets/${assetId}/revenue`);
  },
  
  getTotalRevenue: (assetId: string) => {
    return fetchApi(`/assets/${assetId}/revenue/total`);
  },
  
  getDistribution: (distributionId: string) => {
    return fetchApi(`/revenue/${distributionId}`);
  },
  
  getCoOwnerDistributions: (distributionId: string) => {
    return fetchApi(`/revenue/${distributionId}/co-owners`);
  },
};

// Damage API
export const damageApi = {
  getAssetReports: (assetId: string) => {
    return fetchApi(`/damage/assets/${assetId}/reports`);
  },
  
  getUserAllocations: () => {
    return fetchApi('/damage/allocations/my');
  },
  
  submitReport: (data: any) => {
    return fetchApi('/damage/reports', {
      method: 'POST',
      body: JSON.stringify(data),
    });
  },
  
  getReport: (reportId: string) => {
    return fetchApi(`/damage/reports/${reportId}`);
  },
};

// Export the main API object
export const api = {
  asset: assetApi,
  auth: authApi,
  user: userApi,
  payment: paymentApi,
  governance: governanceApi,
  market: marketApi,
  compliance: complianceApi,
  booking: bookingApi,
  revenue: revenueApi,
  damage: damageApi,
  // Legacy exports for backward compatibility
  post: (endpoint: string, data: any) => fetchApi(endpoint, {
    method: 'POST',
    body: JSON.stringify(data),
  }),
  get: (endpoint: string) => fetchApi(endpoint),
  put: (endpoint: string, data: any) => fetchApi(endpoint, {
    method: 'PUT',
    body: JSON.stringify(data),
  }),
  delete: (endpoint: string) => fetchApi(endpoint, {
    method: 'DELETE',
  }),
};
