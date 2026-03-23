// File I/O module for reading and writing Excel and CSV files

use async_trait::async_trait;
use serde_json::Value;

pub mod excel;
pub mod csv;

pub use excel::ExcelError;
pub use csv::CsvError;

/// File I/O error
#[derive(Debug, thiserror::Error)]
pub enum FileIOError {
    #[error("Excel error: {0}")]
    Excel(#[from] ExcelError),
    #[error("CSV error: {0}")]
    Csv(#[from] CsvError),
    #[error("File not found: {0}")]
    FileNotFound(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// File reader trait
#[async_trait]
pub trait FileReader: Send + Sync {
    /// Read all data from the file
    async fn read(&self) -> Result<Vec<Vec<Value>>, FileIOError>;
    
    /// Read data with headers
    async fn read_with_headers(&self) -> Result<(Vec<String>, Vec<Vec<Value>>), FileIOError>;
}

/// File writer trait
#[async_trait]
pub trait FileWriter: Send + Sync {
    /// Write data to file
    async fn write(&self, data: &[Vec<Value>]) -> Result<(), FileIOError>;
    
    /// Write data with headers to file
    async fn write_with_headers(&self, headers: &[String], data: &[Vec<Value>]) -> Result<(), FileIOError>;
}
