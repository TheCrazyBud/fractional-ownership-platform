use crate::error::AppError;
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use tokio::fs;
use tokio::io::AsyncWriteExt;

/// IPFS service for document storage
/// 
/// For MVP, this is a mock implementation that simulates IPFS storage locally.
/// The real IPFS integration can be added later by replacing this implementation.
#[derive(Clone)]
pub struct IpfsService {
    storage_path: PathBuf,
}

impl IpfsService {
    /// Create a new IPFS service
    /// 
    /// For MVP, documents are stored locally in the specified directory.
    /// In production, this would connect to an IPFS node.
    pub fn new(storage_path: PathBuf) -> Self {
        Self { storage_path }
    }

    /// Upload encrypted document to IPFS (mock implementation)
    /// 
    /// Returns the IPFS CID (Content Identifier)
    /// 
    /// For MVP: Stores the file locally and generates a mock CID based on content hash
    /// For Production: Would upload to actual IPFS node and return real CID
    pub async fn upload(&self, encrypted_data: &[u8]) -> Result<String, AppError> {
        // Generate a mock CID based on content hash (SHA-256)
        let mut hasher = Sha256::new();
        hasher.update(encrypted_data);
        let hash = hasher.finalize();
        let cid = format!("Qm{}", hex::encode(&hash[..20])); // Mock CIDv0 format

        // Create storage directory if it doesn't exist
        fs::create_dir_all(&self.storage_path)
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to create storage directory: {}", e)))?;

        // Store file locally with CID as filename
        let file_path = self.storage_path.join(&cid);
        let mut file = fs::File::create(&file_path)
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to create file: {}", e)))?;

        file.write_all(encrypted_data)
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to write file: {}", e)))?;

        tracing::info!("Uploaded document to mock IPFS with CID: {}", cid);

        Ok(cid)
    }

    /// Retrieve document from IPFS (mock implementation)
    /// 
    /// For MVP: Reads the file from local storage
    /// For Production: Would retrieve from actual IPFS node
    pub async fn retrieve(&self, cid: &str) -> Result<Vec<u8>, AppError> {
        let file_path = self.storage_path.join(cid);
        
        let data = fs::read(&file_path)
            .await
            .map_err(|e| AppError::NotFound(format!("Document not found in IPFS: {}", e)))?;

        Ok(data)
    }

    /// Check if a document exists in IPFS (mock implementation)
    pub async fn exists(&self, cid: &str) -> Result<bool, AppError> {
        let file_path = self.storage_path.join(cid);
        Ok(file_path.exists())
    }

    /// Delete document from IPFS (mock implementation)
    /// 
    /// Note: In real IPFS, content is immutable and cannot be deleted.
    /// This is only for the mock implementation.
    pub async fn delete(&self, cid: &str) -> Result<(), AppError> {
        let file_path = self.storage_path.join(cid);
        
        fs::remove_file(&file_path)
            .await
            .map_err(|e| AppError::InternalError(format!("Failed to delete file: {}", e)))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_upload_and_retrieve() {
        let temp_dir = TempDir::new().unwrap();
        let service = IpfsService::new(temp_dir.path().to_path_buf());

        let data = b"test document content";
        let cid = service.upload(data).await.unwrap();

        assert!(cid.starts_with("Qm"));
        assert_eq!(cid.len(), 42); // CIDv0 length

        let retrieved = service.retrieve(&cid).await.unwrap();
        assert_eq!(retrieved, data);
    }

    #[tokio::test]
    async fn test_exists() {
        let temp_dir = TempDir::new().unwrap();
        let service = IpfsService::new(temp_dir.path().to_path_buf());

        let data = b"test document content";
        let cid = service.upload(data).await.unwrap();

        assert!(service.exists(&cid).await.unwrap());
        assert!(!service.exists("QmInvalidCID").await.unwrap());
    }

    #[tokio::test]
    async fn test_delete() {
        let temp_dir = TempDir::new().unwrap();
        let service = IpfsService::new(temp_dir.path().to_path_buf());

        let data = b"test document content";
        let cid = service.upload(data).await.unwrap();

        assert!(service.exists(&cid).await.unwrap());

        service.delete(&cid).await.unwrap();

        assert!(!service.exists(&cid).await.unwrap());
    }

    #[tokio::test]
    async fn test_retrieve_nonexistent() {
        let temp_dir = TempDir::new().unwrap();
        let service = IpfsService::new(temp_dir.path().to_path_buf());

        let result = service.retrieve("QmNonexistent").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_upload_generates_consistent_cid() {
        let temp_dir = TempDir::new().unwrap();
        let service = IpfsService::new(temp_dir.path().to_path_buf());

        let data = b"test document content";
        let cid1 = service.upload(data).await.unwrap();
        
        // Upload same content again (in a different location for testing)
        let temp_dir2 = TempDir::new().unwrap();
        let service2 = IpfsService::new(temp_dir2.path().to_path_buf());
        let cid2 = service2.upload(data).await.unwrap();

        // Same content should generate same CID
        assert_eq!(cid1, cid2);
    }
}
