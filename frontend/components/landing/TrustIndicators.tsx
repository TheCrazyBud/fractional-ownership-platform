'use client';

interface SecurityBadge {
  name: string;
  logo: string;
  description: string;
}

interface Testimonial {
  quote: string;
  author: string;
  role: string;
  avatar?: string;
  rating?: number;
}

interface TrustIndicator {
  type: 'security' | 'compliance' | 'partner' | 'testimonial' | 'statistic';
  content: SecurityBadge | Testimonial | any;
}

interface TrustIndicatorsProps {
  indicators: TrustIndicator[];
}

function TestimonialCard({ testimonial }: { testimonial: Testimonial }) {
  return (
    <div className="bg-white rounded-xl p-8 shadow-lg">
      {testimonial.rating && (
        <div className="flex mb-4">
          {[...Array(testimonial.rating)].map((_, i) => (
            <svg
              key={i}
              className="w-5 h-5 text-yellow-400 fill-current"
              viewBox="0 0 20 20"
            >
              <path d="M10 15l-5.878 3.09 1.123-6.545L.489 6.91l6.572-.955L10 0l2.939 5.955 6.572.955-4.756 4.635 1.123 6.545z" />
            </svg>
          ))}
        </div>
      )}
      <p className="text-gray-700 italic mb-6 leading-relaxed">"{testimonial.quote}"</p>
      <div className="flex items-center">
        {testimonial.avatar && (
          <div className="w-12 h-12 rounded-full bg-gray-200 mr-4" />
        )}
        <div>
          <div className="font-semibold text-gray-900">{testimonial.author}</div>
          <div className="text-sm text-gray-500">{testimonial.role}</div>
        </div>
      </div>
    </div>
  );
}

function SecurityBadgeCard({ badge }: { badge: SecurityBadge }) {
  return (
    <div className="bg-white rounded-xl p-6 shadow-lg flex flex-col items-center text-center">
      <div className="w-20 h-20 bg-gray-100 rounded-full flex items-center justify-center mb-4">
        <svg className="w-12 h-12 text-blue-600" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z" />
        </svg>
      </div>
      <h4 className="font-bold text-gray-900 mb-2">{badge.name}</h4>
      <p className="text-sm text-gray-600">{badge.description}</p>
    </div>
  );
}

export default function TrustIndicators({ indicators }: TrustIndicatorsProps) {
  const testimonials = indicators.filter((i) => i.type === 'testimonial');
  const badges = indicators.filter((i) => i.type === 'security' || i.type === 'compliance');

  return (
    <div className="container mx-auto px-4">
      <div className="text-center mb-16">
        <h2 className="text-4xl md:text-5xl font-bold text-gray-900 mb-4">
          Trusted by Thousands
        </h2>
        <p className="text-xl text-gray-600 max-w-3xl mx-auto">
          Enterprise-grade security and compliance you can rely on
        </p>
      </div>

      {/* Security Badges */}
      {badges.length > 0 && (
        <div className="grid grid-cols-2 md:grid-cols-4 gap-6 mb-16">
          {badges.map((indicator, idx) => (
            <SecurityBadgeCard key={idx} badge={indicator.content as SecurityBadge} />
          ))}
        </div>
      )}

      {/* Testimonials */}
      {testimonials.length > 0 && (
        <div className="grid grid-cols-1 md:grid-cols-3 gap-8">
          {testimonials.map((indicator, idx) => (
            <TestimonialCard key={idx} testimonial={indicator.content as Testimonial} />
          ))}
        </div>
      )}
    </div>
  );
}
