use crate::error::AppError;
use aes_gcm::{
    aead::{Aead, KeyInit, OsRng},
    Aes256Gcm, Nonce,
};
use rand::RngCore;
use sha2::{Digest, Sha256};

/// Encryption service for document encryption using AES-256-GCM
#[derive(Clone)]
pub struct EncryptionService;

/// Encrypted document with key and nonce
pub struct EncryptedDocument {
    pub encrypted_data: Vec<u8>,
    pub encryption_key: Vec<u8>,
    pub nonce: Vec<u8>,
}

impl EncryptionService {
    /// Create a new encryption service
    pub fn new() -> Self {
        Self
    }

    /// Encrypt document data using AES-256-GCM
    /// 
    /// Generates a unique encryption key and nonce for each document.
    /// Returns the encrypted data, encryption key, and nonce.
    /// 
    /// Requirements 1.2: Platform SHALL store securely with encryption
    pub fn encrypt(&self, data: &[u8]) -> Result<EncryptedDocument, AppError> {
        // Generate a random 256-bit encryption key
        let key = Aes256Gcm::generate_key(&mut OsRng);

        // Generate a random 96-bit nonce (12 bytes)
        let mut nonce_bytes = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        // Create cipher instance
        let cipher = Aes256Gcm::new(&key);

        // Encrypt the data
        let encrypted_data = cipher
            .encrypt(nonce, data)
            .map_err(|e| AppError::InternalError(format!("Encryption failed: {}", e)))?;

        Ok(EncryptedDocument {
            encrypted_data,
            encryption_key: key.to_vec(),
            nonce: nonce_bytes.to_vec(),
        })
    }

    /// Decrypt document data using AES-256-GCM
    /// 
    /// Requires the encryption key and nonce used during encryption.
    pub fn decrypt(
        &self,
        encrypted_data: &[u8],
        key: &[u8],
        nonce: &[u8],
    ) -> Result<Vec<u8>, AppError> {
        // Validate key length (32 bytes for AES-256)
        if key.len() != 32 {
            return Err(AppError::ValidationError(
                "Invalid encryption key length".to_string(),
            ));
        }

        // Validate nonce length (12 bytes)
        if nonce.len() != 12 {
            return Err(AppError::ValidationError(
                "Invalid nonce length".to_string(),
            ));
        }

        // Create cipher instance
        let cipher = Aes256Gcm::new_from_slice(key)
            .map_err(|e| AppError::InternalError(format!("Failed to create cipher: {}", e)))?;

        let nonce = Nonce::from_slice(nonce);

        // Decrypt the data
        let decrypted_data = cipher
            .decrypt(nonce, encrypted_data)
            .map_err(|e| AppError::InternalError(format!("Decryption failed: {}", e)))?;

        Ok(decrypted_data)
    }

    /// Generate a hash of the encryption key for storage
    /// 
    /// The actual encryption key should be stored securely (e.g., in a key management service).
    /// For MVP, we store the hash to verify key integrity.
    pub fn hash_key(&self, key: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(key);
        let hash = hasher.finalize();
        hex::encode(hash)
    }

    /// Combine key and nonce into a single encrypted key blob
    /// 
    /// This is a simple concatenation for MVP. In production, this should be
    /// stored in a proper key management service (KMS).
    pub fn serialize_key_material(&self, key: &[u8], nonce: &[u8]) -> Vec<u8> {
        let mut result = Vec::with_capacity(key.len() + nonce.len());
        result.extend_from_slice(key);
        result.extend_from_slice(nonce);
        result
    }

    /// Extract key and nonce from serialized key material
    pub fn deserialize_key_material(&self, key_material: &[u8]) -> Result<(Vec<u8>, Vec<u8>), AppError> {
        if key_material.len() != 44 {
            // 32 bytes key + 12 bytes nonce
            return Err(AppError::ValidationError(
                "Invalid key material length".to_string(),
            ));
        }

        let key = key_material[..32].to_vec();
        let nonce = key_material[32..].to_vec();

        Ok((key, nonce))
    }
}

impl Default for EncryptionService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt() {
        let service = EncryptionService::new();
        let data = b"This is a test document with sensitive information";

        let encrypted = service.encrypt(data).unwrap();

        assert_ne!(encrypted.encrypted_data, data);
        assert_eq!(encrypted.encryption_key.len(), 32);
        assert_eq!(encrypted.nonce.len(), 12);

        let decrypted = service
            .decrypt(
                &encrypted.encrypted_data,
                &encrypted.encryption_key,
                &encrypted.nonce,
            )
            .unwrap();

        assert_eq!(decrypted, data);
    }

    #[test]
    fn test_encrypt_produces_different_ciphertext() {
        let service = EncryptionService::new();
        let data = b"Test data";

        let encrypted1 = service.encrypt(data).unwrap();
        let encrypted2 = service.encrypt(data).unwrap();

        // Same plaintext should produce different ciphertext due to random nonce
        assert_ne!(encrypted1.encrypted_data, encrypted2.encrypted_data);
        assert_ne!(encrypted1.nonce, encrypted2.nonce);
    }

    #[test]
    fn test_decrypt_with_wrong_key() {
        let service = EncryptionService::new();
        let data = b"Test data";

        let encrypted = service.encrypt(data).unwrap();

        // Generate a different key
        let wrong_key = vec![0u8; 32];

        let result = service.decrypt(
            &encrypted.encrypted_data,
            &wrong_key,
            &encrypted.nonce,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_decrypt_with_wrong_nonce() {
        let service = EncryptionService::new();
        let data = b"Test data";

        let encrypted = service.encrypt(data).unwrap();

        // Use a different nonce
        let wrong_nonce = vec![0u8; 12];

        let result = service.decrypt(
            &encrypted.encrypted_data,
            &encrypted.encryption_key,
            &wrong_nonce,
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_hash_key() {
        let service = EncryptionService::new();
        let key = vec![1u8; 32];

        let hash = service.hash_key(&key);

        assert_eq!(hash.len(), 64); // SHA-256 produces 32 bytes = 64 hex chars
        assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn test_hash_key_consistency() {
        let service = EncryptionService::new();
        let key = vec![1u8; 32];

        let hash1 = service.hash_key(&key);
        let hash2 = service.hash_key(&key);

        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_serialize_deserialize_key_material() {
        let service = EncryptionService::new();
        let key = vec![1u8; 32];
        let nonce = vec![2u8; 12];

        let serialized = service.serialize_key_material(&key, &nonce);
        assert_eq!(serialized.len(), 44);

        let (deserialized_key, deserialized_nonce) = service
            .deserialize_key_material(&serialized)
            .unwrap();

        assert_eq!(deserialized_key, key);
        assert_eq!(deserialized_nonce, nonce);
    }

    #[test]
    fn test_deserialize_invalid_length() {
        let service = EncryptionService::new();
        let invalid_data = vec![0u8; 20];

        let result = service.deserialize_key_material(&invalid_data);
        assert!(result.is_err());
    }

    #[test]
    fn test_decrypt_with_invalid_key_length() {
        let service = EncryptionService::new();
        let encrypted_data = vec![0u8; 16];
        let invalid_key = vec![0u8; 16]; // Wrong length
        let nonce = vec![0u8; 12];

        let result = service.decrypt(&encrypted_data, &invalid_key, &nonce);
        assert!(result.is_err());
    }

    #[test]
    fn test_decrypt_with_invalid_nonce_length() {
        let service = EncryptionService::new();
        let encrypted_data = vec![0u8; 16];
        let key = vec![0u8; 32];
        let invalid_nonce = vec![0u8; 8]; // Wrong length

        let result = service.decrypt(&encrypted_data, &key, &invalid_nonce);
        assert!(result.is_err());
    }
}
