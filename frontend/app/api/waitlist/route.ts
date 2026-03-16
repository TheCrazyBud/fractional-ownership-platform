import { NextRequest, NextResponse } from 'next/server';

interface WaitlistRequest {
  email: string;
  fullName: string;
  investorType: string;
  interests: string[];
  referralSource?: string;
}

interface UTMParameters {
  source?: string;
  medium?: string;
  campaign?: string;
  term?: string;
  content?: string;
}

// Extract UTM parameters from URL or headers
function extractUTMParams(request: NextRequest): UTMParameters | undefined {
  const searchParams = request.nextUrl.searchParams;
  const referer = request.headers.get('referer');
  
  const utmParams: UTMParameters = {};
  
  // Try to get UTM params from query string
  const source = searchParams.get('utm_source');
  const medium = searchParams.get('utm_medium');
  const campaign = searchParams.get('utm_campaign');
  const term = searchParams.get('utm_term');
  const content = searchParams.get('utm_content');
  
  if (source) utmParams.source = source;
  if (medium) utmParams.medium = medium;
  if (campaign) utmParams.campaign = campaign;
  if (term) utmParams.term = term;
  if (content) utmParams.content = content;
  
  // If no UTM params found, try to extract from referer
  if (Object.keys(utmParams).length === 0 && referer) {
    try {
      const refererUrl = new URL(referer);
      const refererParams = refererUrl.searchParams;
      
      const refSource = refererParams.get('utm_source');
      const refMedium = refererParams.get('utm_medium');
      const refCampaign = refererParams.get('utm_campaign');
      
      if (refSource) utmParams.source = refSource;
      if (refMedium) utmParams.medium = refMedium;
      if (refCampaign) utmParams.campaign = refCampaign;
    } catch (e) {
      // Invalid referer URL, ignore
    }
  }
  
  return Object.keys(utmParams).length > 0 ? utmParams : undefined;
}

// Get client IP address
function getClientIP(request: NextRequest): string | undefined {
  // Try various headers that might contain the real IP
  const forwardedFor = request.headers.get('x-forwarded-for');
  const realIP = request.headers.get('x-real-ip');
  const cfConnectingIP = request.headers.get('cf-connecting-ip');
  
  if (cfConnectingIP) return cfConnectingIP;
  if (realIP) return realIP;
  if (forwardedFor) {
    // x-forwarded-for can contain multiple IPs, take the first one
    return forwardedFor.split(',')[0].trim();
  }
  
  return undefined;
}

export async function POST(request: NextRequest) {
  try {
    // Parse request body
    const body: WaitlistRequest = await request.json();
    
    // Extract metadata
    const ipAddress = getClientIP(request);
    const userAgent = request.headers.get('user-agent') || undefined;
    const utmParams = extractUTMParams(request);
    
    // Prepare request for backend
    const backendRequest = {
      email: body.email,
      full_name: body.fullName,
      investor_type: body.investorType,
      interests: body.interests,
      referral_source: body.referralSource,
      utm_params: utmParams,
    };
    
    // Get backend URL from environment
    const backendUrl = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8083';
    
    // Forward request to Rust backend
    const backendResponse = await fetch(`${backendUrl}/waitlist/register`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        'X-Forwarded-For': ipAddress || '',
        'User-Agent': userAgent || '',
      },
      body: JSON.stringify(backendRequest),
    });
    
    // Handle backend response
    if (!backendResponse.ok) {
      const errorData = await backendResponse.json().catch(() => ({}));
      
      // Handle specific error cases
      if (backendResponse.status === 409) {
        return NextResponse.json(
          { 
            success: false,
            error: 'This email is already on the waitlist',
            code: 'DUPLICATE_EMAIL'
          },
          { status: 409 }
        );
      }
      
      if (backendResponse.status === 400) {
        return NextResponse.json(
          { 
            success: false,
            error: errorData.error || 'Invalid request data',
            code: 'VALIDATION_ERROR'
          },
          { status: 400 }
        );
      }
      
      // Generic error
      return NextResponse.json(
        { 
          success: false,
          error: 'Failed to register. Please try again.',
          code: 'SERVER_ERROR'
        },
        { status: 500 }
      );
    }
    
    // Success response
    const responseData = await backendResponse.json();
    
    return NextResponse.json(
      {
        success: true,
        message: 'Successfully joined the waitlist!',
        data: responseData,
      },
      { status: 201 }
    );
    
  } catch (error) {
    console.error('Waitlist API error:', error);
    
    return NextResponse.json(
      { 
        success: false,
        error: 'An unexpected error occurred. Please try again.',
        code: 'INTERNAL_ERROR'
      },
      { status: 500 }
    );
  }
}

// OPTIONS handler for CORS preflight
export async function OPTIONS(request: NextRequest) {
  return new NextResponse(null, {
    status: 200,
    headers: {
      'Access-Control-Allow-Origin': '*',
      'Access-Control-Allow-Methods': 'POST, OPTIONS',
      'Access-Control-Allow-Headers': 'Content-Type',
    },
  });
}
