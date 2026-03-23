// Error definitions for the application

use thiserror::Error;

/// Configuration-related errors
#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Config directory not found")]
    ConfigDirNotFound,
    #[error("Data source not found: {0}")]
    DataSourceNotFound(String),
}

/// Database-related errors
#[derive(Error, Debug)]
pub enum DatabaseError {
    #[error("Connection error: {0}")]
    ConnectionError(String),
    #[error("Query error: {0}")]
    QueryError(String),
    #[error("Driver not found: {0}")]
    DriverNotFound(String),
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
    #[error("Authentication failed")]
    AuthenticationFailed,
    #[error("Timeout")]
    Timeout,
}

/// File I/O errors
#[derive(Error, Debug)]
pub enum FileIOError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("File not found: {0}")]
    FileNotFound(String),
    #[error("Invalid file format: {0}")]
    InvalidFormat(String),
    #[error("Read error: {0}")]
    ReadError(String),
    #[error("Write error: {0}")]
    WriteError(String),
    #[error("File too large")]
    FileTooLarge,
}

/// Export-related errors
#[derive(Error, Debug)]
pub enum ExportError {
    #[error("No data to export")]
    NoData,
    #[error("Export failed: {0}")]
    ExportFailed(String),
    #[error("Target file error: {0}")]
    TargetFileError(#[from] FileIOError),
    #[error("Database error: {0}")]
    DatabaseError(#[from] DatabaseError),
}

/// Cryptographic errors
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
