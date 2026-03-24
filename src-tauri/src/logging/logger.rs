// Logger implementation using tracing framework

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum LogError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Log directory not found")]
    LogDirNotFound,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Debug => "DEBUG",
            LogLevel::Info => "INFO",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp: String,
    pub level: String,
    pub message: String,
    pub module: Option<String>,
}

pub struct Logger {
    log_dir: PathBuf,
    log_level: String,
    max_file_size_mb: u64,
    max_log_files: usize,
}

impl Logger {
    /// Create a new Logger instance
    pub fn new() -> Result<Self, LogError> {
        let log_dir = Self::get_log_dir()?;
        fs::create_dir_all(&log_dir)?;
        
        Ok(Self {
            log_dir,
            log_level: "info".to_string(),
            max_file_size_mb: 10,
            max_log_files: 30, // Keep about 30 days of logs (1 per day)
        })
    }
    
    /// Get the log directory
    fn get_log_dir() -> Result<PathBuf, LogError> {
        dirs::data_local_dir()
            .map(|dir| dir.join("data_export").join("logs"))
            .ok_or(LogError::LogDirNotFound)
    }
    
    /// Initialize the tracing subscriber
    pub fn init(&self) {
        use tracing_subscriber::layer::SubscriberExt;
        use tracing_subscriber::util::SubscriberInitExt;
        
        // Create file appender
        let file_appender = tracing_appender::rolling::daily(&self.log_dir, "data_export.log");
        let (file_non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
        
        // Parse log level from environment or use default
        let log_level = std::env::var("RUST_LOG")
            .unwrap_or_else(|_| self.log_level.clone());
        
        // Build filter
        let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(&log_level));
        
        // Create file layer
        let file_layer = tracing_subscriber::fmt::layer()
            .with_writer(file_non_blocking)
            .with_target(true)
            .with_file(true)
            .with_line_number(true);
        
        // Create console layer for development
        let console_layer = tracing_subscriber::fmt::layer()
            .with_writer(std::io::stdout)
            .with_target(true)
            .with_file(false)
            .with_line_number(false);
        
        // Combine layers and set global subscriber
        tracing_subscriber::registry()
            .with(env_filter)
            .with(file_layer)
            .with(console_layer)
            .init();
    }
    
    /// Set the log level
    pub fn set_log_level(&mut self, level: LogLevel) {
        self.log_level = match level {
            LogLevel::Debug => "debug".to_string(),
            LogLevel::Info => "info".to_string(),
            LogLevel::Warn => "warn".to_string(),
            LogLevel::Error => "error".to_string(),
        };
    }
    
    /// Log a message (uses tracing macros)
    pub fn log(&self, level: LogLevel, message: &str) {
        match level {
            LogLevel::Debug => tracing::debug!("{}", message),
            LogLevel::Info => tracing::info!("{}", message),
            LogLevel::Warn => tracing::warn!("{}", message),
            LogLevel::Error => tracing::error!("{}", message),
        }
    }
    
    /// Clean old log files
    pub fn clean_old_logs(&self) -> Result<Vec<String>, LogError> {
        let mut deleted_files = Vec::new();
        let mut log_files: Vec<(PathBuf, DateTime<Utc>)> = Vec::new();
        
        // Read all log files
        for entry in fs::read_dir(&self.log_dir)? {
            let entry = entry?;
            let path = entry.path();
            
            // Only process log files
            if path.is_file() && path.extension().map_or(false, |ext| ext == "log") {
                // Get file metadata
                if let Ok(metadata) = entry.metadata() {
                    if let Ok(modified) = metadata.modified() {
                        let modified_dt: DateTime<Utc> = modified.into();
                        log_files.push((path.clone(), modified_dt));
                    }
                }
            }
        }
        
        // Sort by modification time (oldest first)
        log_files.sort_by(|a, b| a.1.cmp(&b.1));
        
        // Delete old files if we have more than max_log_files
        while log_files.len() > self.max_log_files {
            let (path, _dt) = log_files.remove(0);
            if let Some(filename) = path.file_name() {
                let filename_str = filename.to_string_lossy().to_string();
                fs::remove_file(&path)?;
                deleted_files.push(filename_str);
            }
        }
        
        Ok(deleted_files)
    }
    
    /// Get all log files
    pub fn get_log_files(&self) -> Result<Vec<String>, LogError> {
        let mut files = Vec::new();
        
        for entry in fs::read_dir(&self.log_dir)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_file() {
                if let Some(filename) = path.file_name() {
                    files.push(filename.to_string_lossy().to_string());
                }
            }
        }
        
        files.sort();
        Ok(files)
    }
    
    /// Read log file contents
    pub fn read_log_file(&self, filename: &str) -> Result<String, LogError> {
        let file_path = self.log_dir.join(filename);
        let content = fs::read_to_string(file_path)?;
        Ok(content)
    }
    
    /// Clear all log files
    pub fn clear_logs(&self) -> Result<Vec<String>, LogError> {
        let mut deleted_files = Vec::new();
        
        for entry in fs::read_dir(&self.log_dir)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_file() {
                if let Some(filename) = path.file_name() {
                    let filename_str = filename.to_string_lossy().to_string();
                    fs::remove_file(&path)?;
                    deleted_files.push(filename_str);
                }
            }
        }
        
        Ok(deleted_files)
    }
}

impl Default for Logger {
    fn default() -> Self {
        Self::new().expect("Failed to create logger")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_logger_creation() {
        let logger = Logger::new();
        assert!(logger.is_ok());
    }
    
    #[test]
    fn test_log_level_conversion() {
        assert_eq!(LogLevel::Debug.as_str(), "DEBUG");
        assert_eq!(LogLevel::Info.as_str(), "INFO");
        assert_eq!(LogLevel::Warn.as_str(), "WARN");
        assert_eq!(LogLevel::Error.as_str(), "ERROR");
    }
}
