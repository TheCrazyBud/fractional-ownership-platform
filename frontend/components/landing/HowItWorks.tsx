'use client';

interface WorkflowStep {
  step: number;
  title: string;
  description: string;
  icon: string;
  image?: string;
}

interface HowItWorksProps {
  steps: WorkflowStep[];
  layout?: 'vertical' | 'horizontal' | 'timeline';
}

// Icon mapping
const IconMap: Record<string, React.FC<{ className?: string }>> = {
  UserCheck: ({ className }) => (
    <svg className={className} fill="none" viewBox="0 0 24 24" stroke="currentColor">
      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M16 7a4 4 0 11-8 0 4 4 0 018 0zM12 14a7 7 0 00-7 7h14a7 7 0 00-7-7z" />
    </svg>
  ),
  Search: ({ className }) => (
    <svg className={className} fill="none" viewBox="0 0 24 24" stroke="currentColor">
      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
    </svg>
  ),
  Coins: ({ className }) => (
    <svg className={className} fill="none" viewBox="0 0 24 24" stroke="currentColor">
      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 8c-1.657 0-3 .895-3 2s1.343 2 3 2 3 .895 3 2-1.343 2-3 2m0-8c1.11 0 2.08.402 2.599 1M12 8V7m0 1v8m0 0v1m0-1c-1.11 0-2.08-.402-2.599-1M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
    </svg>
  ),
  ArrowLeftRight: ({ className }) => (
    <svg className={className} fill="none" viewBox="0 0 24 24" stroke="currentColor">
      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 7h12m0 0l-4-4m4 4l-4 4m0 6H4m0 0l4 4m-4-4l4-4" />
    </svg>
  ),
};

function StepCard({ step, isLast }: { step: WorkflowStep; isLast: boolean }) {
  const Icon = IconMap[step.icon] || IconMap.UserCheck;

  return (
    <div className="relative flex flex-col items-center text-center">
      {/* Step Number Circle */}
      <div className="relative z-10 w-20 h-20 bg-blue-600 rounded-full flex items-center justify-center mb-6 shadow-lg">
        <span className="text-3xl font-bold text-white">{step.step}</span>
      </div>

      {/* Connecting Line (not on last step in horizontal layout) */}
      {!isLast && (
        <div className="hidden lg:block absolute top-10 left-1/2 w-full h-0.5 bg-blue-200 -z-10" />
      )}

      {/* Icon */}
      <div className="w-16 h-16 bg-blue-100 rounded-lg flex items-center justify-center mb-4">
        <Icon className="w-10 h-10 text-blue-600" />
      </div>

      {/* Title */}
      <h3 className="text-2xl font-bold text-gray-900 mb-3">{step.title}</h3>

      {/* Description */}
      <p className="text-gray-600 leading-relaxed max-w-xs">{step.description}</p>
    </div>
  );
}

export default function HowItWorks({ steps, layout = 'horizontal' }: HowItWorksProps) {
  return (
    <div className="container mx-auto px-4">
      {/* Section Header */}
      <div className="text-center mb-16">
        <h2 className="text-4xl md:text-5xl font-bold text-gray-900 mb-4">
          How It Works
        </h2>
        <p className="text-xl text-gray-600 max-w-3xl mx-auto">
          Start investing in luxury assets in four simple steps
        </p>
      </div>

      {/* Steps Container */}
      {layout === 'horizontal' ? (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-12 lg:gap-8 relative">
          {steps.map((step, index) => (
            <StepCard
              key={step.step}
              step={step}
              isLast={index === steps.length - 1}
            />
          ))}
        </div>
      ) : (
        <div className="max-w-2xl mx-auto space-y-12">
          {steps.map((step) => (
            <div key={step.step} className="flex gap-6">
              {/* Step Number */}
              <div className="flex-shrink-0">
                <div className="w-16 h-16 bg-blue-600 rounded-full flex items-center justify-center shadow-lg">
                  <span className="text-2xl font-bold text-white">{step.step}</span>
                </div>
              </div>

              {/* Content */}
              <div className="flex-1 pt-2">
                <h3 className="text-2xl font-bold text-gray-900 mb-2">{step.title}</h3>
                <p className="text-gray-600 leading-relaxed">{step.description}</p>
              </div>
            </div>
          ))}
        </div>
      )}

      {/* Call to Action */}
      <div className="text-center mt-16">
        <a
          href="#waitlist"
          className="inline-block px-8 py-4 bg-blue-600 text-white font-semibold rounded-lg hover:bg-blue-700 transition-colors duration-200 shadow-lg hover:shadow-xl"
        >
          Get Started Today
        </a>
      </div>
    </div>
  );
}
