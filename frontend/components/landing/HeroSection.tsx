'use client';

import Link from 'next/link';

interface CTAButton {
  text: string;
  href: string;
  variant: 'primary' | 'secondary' | 'outline';
}

interface PlatformStats {
  totalAssets: number;
  totalValue: string;
  activeInvestors: number;
}

interface HeroSectionProps {
  headline: string;
  subheadline: string;
  ctaPrimary: CTAButton;
  ctaSecondary?: CTAButton;
  backgroundImage?: string;
  stats?: PlatformStats;
}

export default function HeroSection({
  headline,
  subheadline,
  ctaPrimary,
  ctaSecondary,
  backgroundImage,
  stats,
}: HeroSectionProps) {
  const handleCTAClick = (href: string) => {
    if (href.startsWith('#')) {
      const element = document.querySelector(href);
      element?.scrollIntoView({ behavior: 'smooth' });
    }
  };

  return (
    <section
      className="relative min-h-screen flex items-center justify-center overflow-hidden"
      style={
        backgroundImage
          ? {
              backgroundImage: `linear-gradient(rgba(0, 0, 0, 0.5), rgba(0, 0, 0, 0.5)), url(${backgroundImage})`,
              backgroundSize: 'cover',
              backgroundPosition: 'center',
            }
          : undefined
      }
    >
      {/* Background Gradient */}
      {!backgroundImage && (
        <div className="absolute inset-0 bg-gradient-to-br from-blue-600 via-purple-600 to-pink-600 opacity-10" />
      )}

      {/* Content Container */}
      <div className="container mx-auto px-4 py-20 relative z-10">
        <div className="max-w-4xl mx-auto text-center">
          {/* Headline */}
          <h1 className="text-5xl md:text-6xl lg:text-7xl font-bold text-gray-900 mb-6 leading-tight">
            {headline}
          </h1>

          {/* Subheadline */}
          <p className="text-xl md:text-2xl text-gray-600 mb-10 leading-relaxed max-w-3xl mx-auto">
            {subheadline}
          </p>

          {/* CTA Buttons */}
          <div className="flex flex-col sm:flex-row gap-4 justify-center mb-16">
            <Link
              href={ctaPrimary.href}
              onClick={(e) => {
                if (ctaPrimary.href.startsWith('#')) {
                  e.preventDefault();
                  handleCTAClick(ctaPrimary.href);
                }
              }}
              className={`
                px-8 py-4 rounded-lg font-semibold text-lg transition-all duration-200
                ${
                  ctaPrimary.variant === 'primary'
                    ? 'bg-blue-600 text-white hover:bg-blue-700 shadow-lg hover:shadow-xl'
                    : ctaPrimary.variant === 'secondary'
                    ? 'bg-gray-800 text-white hover:bg-gray-900'
                    : 'border-2 border-gray-800 text-gray-800 hover:bg-gray-800 hover:text-white'
                }
              `}
            >
              {ctaPrimary.text}
            </Link>

            {ctaSecondary && (
              <Link
                href={ctaSecondary.href}
                onClick={(e) => {
                  if (ctaSecondary.href.startsWith('#')) {
                    e.preventDefault();
                    handleCTAClick(ctaSecondary.href);
                  }
                }}
                className={`
                  px-8 py-4 rounded-lg font-semibold text-lg transition-all duration-200
                  ${
                    ctaSecondary.variant === 'primary'
                      ? 'bg-blue-600 text-white hover:bg-blue-700 shadow-lg hover:shadow-xl'
                      : ctaSecondary.variant === 'secondary'
                      ? 'bg-gray-800 text-white hover:bg-gray-900'
                      : 'border-2 border-gray-800 text-gray-800 hover:bg-gray-800 hover:text-white'
                  }
                `}
              >
                {ctaSecondary.text}
              </Link>
            )}
          </div>

          {/* Platform Stats */}
          {stats && (
            <div className="grid grid-cols-1 md:grid-cols-3 gap-8 max-w-3xl mx-auto">
              <div className="bg-white/80 backdrop-blur-sm rounded-lg p-6 shadow-lg">
                <div className="text-4xl font-bold text-blue-600 mb-2">
                  {stats.totalAssets}+
                </div>
                <div className="text-gray-600 font-medium">Assets Available</div>
              </div>

              <div className="bg-white/80 backdrop-blur-sm rounded-lg p-6 shadow-lg">
                <div className="text-4xl font-bold text-blue-600 mb-2">
                  {stats.totalValue}
                </div>
                <div className="text-gray-600 font-medium">Total Value</div>
              </div>

              <div className="bg-white/80 backdrop-blur-sm rounded-lg p-6 shadow-lg">
                <div className="text-4xl font-bold text-blue-600 mb-2">
                  {stats.activeInvestors.toLocaleString()}+
                </div>
                <div className="text-gray-600 font-medium">Active Investors</div>
              </div>
            </div>
          )}
        </div>
      </div>

      {/* Scroll Indicator */}
      <div className="absolute bottom-8 left-1/2 transform -translate-x-1/2 animate-bounce">
        <svg
          className="w-6 h-6 text-gray-400"
          fill="none"
          strokeLinecap="round"
          strokeLinejoin="round"
          strokeWidth="2"
          viewBox="0 0 24 24"
          stroke="currentColor"
        >
          <path d="M19 14l-7 7m0 0l-7-7m7 7V3"></path>
        </svg>
      </div>
    </section>
  );
}
