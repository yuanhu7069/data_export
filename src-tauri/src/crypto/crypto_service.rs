// Cryptographic service implementation
// Uses AES-256-GCM for encryption and Argon2 for key derivation

use argon2::{
    Argon2,
};
use aes_gcm::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum CryptoError {
    #[error("Encryption error: {0}")]
    Encryption(String),
    #[error("Decryption error: {0}")]
    Decryption(String),
    #[error("Invalid Base64 encoding")]
    InvalidBase64,
    #[error("Key derivation error: {0}")]
    KeyDerivation(String),
    #[error("Invalid ciphertext format")]
    InvalidFormat,
}

pub struct CryptoService {
    // The master key could be stored securely in the future
    // For now, we'll derive it from a password if needed
}

impl CryptoService {
    /// Create a new CryptoService
    pub fn new() -> Self {
        Self {}
    }
    
    /// Derive a key from a password using Argon2
    pub fn derive_key(password: &str, _salt: &str) -> Result<Vec<u8>, CryptoError> {
        use argon2::password_hash::{PasswordHasher, SaltString, rand_core::OsRng};

        // Argon2id with recommended parameters
        let argon2 = Argon2::default();

        // Generate hash
        let binding = SaltString::generate(&mut OsRng);
        let password_hash = argon2
            .hash_password(password.as_bytes(), &binding)
            .map_err(|e| CryptoError::KeyDerivation(e.to_string()))?;

        // Extract hash bytes (32 bytes for AES-256)
        let hash = password_hash.hash.ok_or(CryptoError::KeyDerivation(
            "No hash generated".to_string(),
        ))?;

        Ok(hash.as_bytes().to_vec())
    }
    
    /// Encrypt data using AES-256-GCM
    /// Returns a Base64 encoded string: nonce:ciphertext
    pub fn encrypt(plaintext: &str, key: &[u8]) -> Result<String, CryptoError> {
        if key.len() != 32 {
            return Err(CryptoError::Encryption(
                "Key must be 32 bytes for AES-256".to_string(),
            ));
        }
        
        // Create cipher from key
        let cipher = Aes256Gcm::new_from_slice(key)
            .map_err(|e| CryptoError::Encryption(e.to_string()))?;
        
        // Generate random nonce
        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
        
        // Encrypt
        let ciphertext = cipher
            .encrypt(&nonce, plaintext.as_bytes())
            .map_err(|e| CryptoError::Encryption(e.to_string()))?;
        
        // Format: nonce_base64:ciphertext_base64
        let nonce_b64 = STANDARD.encode(&nonce);
        let ciphertext_b64 = STANDARD.encode(&ciphertext);
        
        Ok(format!("{}:{}", nonce_b64, ciphertext_b64))
    }
    
    /// Decrypt data using AES-256-GCM
    /// Expects Base64 encoded string in format: nonce:ciphertext
    pub fn decrypt(encrypted: &str, key: &[u8]) -> Result<String, CryptoError> {
        if key.len() != 32 {
            return Err(CryptoError::Decryption(
                "Key must be 32 bytes for AES-256".to_string(),
            ));
        }
        
        // Parse format: nonce_base64:ciphertext_base64
        let parts: Vec<&str> = encrypted.split(':').collect();
        if parts.len() != 2 {
            return Err(CryptoError::InvalidFormat);
        }
        
        // Decode nonce and ciphertext
        let nonce = STANDARD
            .decode(parts[0])
            .map_err(|_| CryptoError::InvalidBase64)?;
        let ciphertext = STANDARD
            .decode(parts[1])
            .map_err(|_| CryptoError::InvalidBase64)?;
        
        // Ensure nonce is correct length (12 bytes for AES-GCM)
        if nonce.len() != 12 {
            return Err(CryptoError::Decryption(
                "Invalid nonce length".to_string(),
            ));
        }
        
        // Create cipher
        let cipher = Aes256Gcm::new_from_slice(key)
            .map_err(|e| CryptoError::Decryption(e.to_string()))?;
        
        // Create nonce from bytes
        let nonce_array = Nonce::from_slice(&nonce);
        
        // Decrypt
        let plaintext = cipher
            .decrypt(nonce_array, ciphertext.as_ref())
            .map_err(|e| CryptoError::Decryption(e.to_string()))?;
        
        String::from_utf8(plaintext)
            .map_err(|e| CryptoError::Decryption(e.to_string()))
    }
    
    /// Encrypt a password field (convenience method)
    /// Uses a fixed salt for simplicity (in production, use a unique salt per encryption)
    pub fn encrypt_password(password: &str) -> Result<String, CryptoError> {
        // In production, you might want to store the master key securely
        // or derive it from user input
        let master_key = Self::get_master_key();
        Self::encrypt(password, &master_key)
    }
    
    /// Decrypt a password field (convenience method)
    pub fn decrypt_password(encrypted_password: &str) -> Result<String, CryptoError> {
        let master_key = Self::get_master_key();
        Self::decrypt(encrypted_password, &master_key)
    }
    
    /// Get or derive the master key
    /// This is a simplified implementation
    /// In production, you would store this securely or derive from user input
    fn get_master_key() -> Vec<u8> {
        // Fixed salt for key derivation
        let salt = "data_export_master_key_salt_v1";
        
        // Derive key from a hardcoded password (NOT SECURE for production)
        // In production, derive from user input or use a key management system
        let password = "data_export_master_password_change_me";
        
        Self::derive_key(password, salt).unwrap_or_else(|_| {
            // Fallback to a fixed key if derivation fails (for testing only)
            vec![
                0u8; 32
            ]
        })
    }
}

impl Default for CryptoService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_encryption_decryption() {
        let plaintext = "Hello, World!";
        let key = vec![0u8; 32]; // 32-byte key
        
        let encrypted = CryptoService::encrypt(plaintext, &key).unwrap();
        let decrypted = CryptoService::decrypt(&encrypted, &key).unwrap();
        
        assert_eq!(plaintext, decrypted);
    }
    
    #[test]
    fn test_key_derivation() {
        let password = "test_password";
        let salt = "test_salt";
        
        let key1 = CryptoService::derive_key(password, salt).unwrap();
        let key2 = CryptoService::derive_key(password, salt).unwrap();
        
        // Same password and salt should produce same key
        assert_eq!(key1, key2);
        assert_eq!(key1.len(), 32); // Argon2 output should be 32 bytes
    }
    
    #[test]
    fn test_password_encryption() {
        let password = "my_secret_password";
        
        let encrypted = CryptoService::encrypt_password(password).unwrap();
        let decrypted = CryptoService::decrypt_password(&encrypted).unwrap();
        
        assert_eq!(password, decrypted);
    }
}
