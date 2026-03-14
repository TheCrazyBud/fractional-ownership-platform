'use client';

import { useEffect, useState } from 'react';
import { useWallet } from '@/lib/wallet';
import { api } from '@/lib/api';
import { KYCGuard } from '@/components/KYCGuard';

interface Document {
  id: string;
  asset_id: string;
  document_type: string;
  file_name: string;
  ipfs_hash: string;
  encrypted: boolean;
  uploaded_at: string;
  metadata?: any;
}

interface TaxDocument {
  id: string;
  user_id: string;
  tax_year: number;
  document_type: string;
  form_type: string;
  generated_at: string;
  filed_at?: string;
  status: string;
}

export default function DocumentsPage() {
  const [assetDocuments, setAssetDocuments] = useState<Document[]>([]);
  const [taxDocuments, setTaxDocuments] = useState<TaxDocument[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [activeTab, setActiveTab] = useState<'asset' | 'tax'>('asset');

  const { isAuthenticated, address } = useWallet();

  useEffect(() => {
    if (isAuthenticated && address) {
      loadDocuments();
    }
  }, [isAuthenticated, address, activeTab]);

  const loadDocuments = async () => {
    try {
      setLoading(true);
      
      if (activeTab === 'asset') {
        // Load asset documents from user's portfolio
        const portfolio = await api.get(`/users/me/portfolio`);
        const allDocs: Document[] = [];
        
        for (const asset of portfolio.assets || []) {
          try {
            const docs = await api.get(`/assets/${asset.assetId}/documents`);
            allDocs.push(...docs);
          } catch (e) {
            // Asset may not have documents
          }
        }
        
        setAssetDocuments(allDocs);
      } else {
        // Load tax documents
        try {
          const taxDocs = await api.get(`/tax/user/me/documents`);
          setTaxDocuments(taxDocs);
        } catch (e) {
          setTaxDocuments([]);
        }
      }
    } catch (err: any) {
      setError(err.message || 'Failed to load documents');
    } finally {
      setLoading(false);
    }
  };

  const downloadDocument = async (ipfsHash: string, fileName: string) => {
    try {
      // In production, this would fetch from IPFS
      window.open(`https://ipfs.io/ipfs/${ipfsHash}`, '_blank');
    } catch (err: any) {
      console.error('Failed to download document:', err);
    }
  };

  if (!isAuthenticated) {
    return (
      <div className="container mx-auto px-4 py-8">
        <div className="text-center">
          <h1 className="text-2xl font-bold mb-4">Documents</h1>
          <p className="text-gray-600">Please connect your wallet to view documents</p>
        </div>
      </div>
    );
  }

  return (
    <KYCGuard>
      <div className="container mx-auto px-4 py-8">
        <h1 className="text-3xl font-bold mb-8">Documents</h1>

        <div className="flex space-x-4 mb-6">
          <button
            onClick={() => setActiveTab('asset')}
            className={`px-6 py-2 rounded-lg font-medium transition-colors ${
              activeTab === 'asset'
                ? 'bg-blue-600 text-white'
                : 'bg-gray-100 text-gray-700 hover:bg-gray-200'
            }`}
          >
            Asset Documents
          </button>
          <button
            onClick={() => setActiveTab('tax')}
            className={`px-6 py-2 rounded-lg font-medium transition-colors ${
              activeTab === 'tax'
                ? 'bg-blue-600 text-white'
                : 'bg-gray-100 text-gray-700 hover:bg-gray-200'
            }`}
          >
            Tax Documents
          </button>
        </div>

        {loading && (
          <div className="text-center py-12">
            <div className="inline-block animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600"></div>
            <p className="mt-4 text-gray-600">Loading documents...</p>
          </div>
        )}

        {error && (
          <div className="bg-red-50 border border-red-200 rounded-lg p-4 mb-6">
            <p className="text-red-800">{error}</p>
          </div>
        )}

        {!loading && !error && activeTab === 'asset' && (
          <div className="space-y-4">
            {assetDocuments.length === 0 ? (
              <div className="text-center py-12 bg-gray-50 rounded-lg">
                <p className="text-gray-600">No asset documents found</p>
              </div>
            ) : (
              assetDocuments.map((doc) => (
                <div key={doc.id} className="bg-white border rounded-lg p-6 shadow-sm">
                  <div className="flex justify-between items-start">
                    <div className="flex-1">
                      <h3 className="text-lg font-semibold mb-2">{doc.file_name}</h3>
                      <div className="space-y-1 text-sm text-gray-600">
                        <p>Type: {doc.document_type}</p>
                        <p>Uploaded: {new Date(doc.uploaded_at).toLocaleDateString()}</p>
                        {doc.encrypted && (
                          <span className="inline-block px-2 py-1 bg-green-100 text-green-800 rounded text-xs">
                            Encrypted
                          </span>
                        )}
                      </div>
                    </div>
                    <button
                      onClick={() => downloadDocument(doc.ipfs_hash, doc.file_name)}
                      className="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors"
                    >
                      Download
                    </button>
                  </div>
                </div>
              ))
            )}
          </div>
        )}

        {!loading && !error && activeTab === 'tax' && (
          <div className="space-y-4">
            {taxDocuments.length === 0 ? (
              <div className="text-center py-12 bg-gray-50 rounded-lg">
                <p className="text-gray-600">No tax documents found</p>
              </div>
            ) : (
              taxDocuments.map((doc) => (
                <div key={doc.id} className="bg-white border rounded-lg p-6 shadow-sm">
                  <div className="flex justify-between items-start">
                    <div className="flex-1">
                      <h3 className="text-lg font-semibold mb-2">
                        {doc.form_type} - Tax Year {doc.tax_year}
                      </h3>
                      <div className="space-y-1 text-sm text-gray-600">
                        <p>Type: {doc.document_type}</p>
                        <p>Generated: {new Date(doc.generated_at).toLocaleDateString()}</p>
                        {doc.filed_at && (
                          <p>Filed: {new Date(doc.filed_at).toLocaleDateString()}</p>
                        )}
                      </div>
                    </div>
                    <div className="text-right">
                      <span className={`inline-block px-3 py-1 rounded-full text-sm font-medium mb-2 ${
                        doc.status === 'FILED' ? 'bg-green-100 text-green-800' :
                        doc.status === 'GENERATED' ? 'bg-blue-100 text-blue-800' :
                        'bg-gray-100 text-gray-800'
                      }`}>
                        {doc.status}
                      </span>
                      <button
                        className="block w-full px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors"
                      >
                        Download
                      </button>
                    </div>
                  </div>
                </div>
              ))
            )}
          </div>
        )}
      </div>
    </KYCGuard>
  );
}
