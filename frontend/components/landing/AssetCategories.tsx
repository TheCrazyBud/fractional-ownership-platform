'use client';

import Image from 'next/image';

interface AssetCategory {
  id: string;
  name: string;
  description: string;
  image: string;
  exampleAssets: string[];
  minInvestment: string;
  expectedReturn: string;
}

interface AssetCategoriesProps {
  categories: AssetCategory[];
  featured?: string[];
}

export default function AssetCategories({ categories, featured }: AssetCategoriesProps) {
  return (
    <div className="container mx-auto px-4">
      <div className="text-center mb-16">
        <h2 className="text-4xl md:text-5xl font-bold text-gray-900 mb-4">
          Explore Asset Categories
        </h2>
        <p className="text-xl text-gray-600 max-w-3xl mx-auto">
          Diversify your portfolio across multiple high-value asset classes
        </p>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-8">
        {categories.map((category) => (
          <div
            key={category.id}
            className="bg-white rounded-xl overflow-hidden shadow-lg hover:shadow-2xl transition-all duration-300 hover:-translate-y-1"
          >
            <div className="relative h-64 bg-gray-200">
              <div className="absolute inset-0 bg-gradient-to-t from-black/60 to-transparent z-10" />
              <div className="absolute bottom-4 left-4 z-20">
                <h3 className="text-2xl font-bold text-white mb-1">{category.name}</h3>
              </div>
            </div>

            <div className="p-6">
              <p className="text-gray-600 mb-4">{category.description}</p>

              <div className="mb-4">
                <h4 className="font-semibold text-gray-900 mb-2">Example Assets:</h4>
                <ul className="space-y-1">
                  {category.exampleAssets.map((asset, idx) => (
                    <li key={idx} className="text-gray-600 text-sm flex items-center">
                      <span className="w-1.5 h-1.5 bg-blue-600 rounded-full mr-2" />
                      {asset}
                    </li>
                  ))}
                </ul>
              </div>

              <div className="flex justify-between items-center pt-4 border-t border-gray-200">
                <div>
                  <div className="text-sm text-gray-500">Min. Investment</div>
                  <div className="font-bold text-gray-900">{category.minInvestment}</div>
                </div>
                <div className="text-right">
                  <div className="text-sm text-gray-500">Expected Return</div>
                  <div className="font-bold text-green-600">{category.expectedReturn}</div>
                </div>
              </div>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
