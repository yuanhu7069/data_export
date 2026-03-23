// Configuration manager implementation

use super::types::{AppConfig, AppSettings, DataSourceConfig};
use thiserror::Error;
use std::fs;
use std::path::PathBuf;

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

pub struct ConfigManager {
    config_path: PathBuf,
    config: AppConfig,
}

impl ConfigManager {
    /// Create a new ConfigManager with the default config directory
    pub fn new() -> Result<Self, ConfigError> {
        let config_dir = Self::get_config_dir()?;
        let config_path = config_dir.join("config.json");
        
        // Ensure config directory exists
        fs::create_dir_all(&config_dir)?;
        
        let config = if config_path.exists() {
            Self::load_config_from_file(&config_path)?
        } else {
            AppConfig::default()
        };
        
        Ok(Self { config_path, config })
    }
    
    /// Get the default configuration directory
    fn get_config_dir() -> Result<PathBuf, ConfigError> {
        dirs::config_dir()
            .map(|dir| dir.join("data_export"))
            .ok_or(ConfigError::ConfigDirNotFound)
    }
    
    /// Load configuration from file
    fn load_config_from_file(path: &PathBuf) -> Result<AppConfig, ConfigError> {
        let content = fs::read_to_string(path)?;
        let config: AppConfig = serde_json::from_str(&content)?;
        Ok(config)
    }
    
    /// Save configuration to file
    pub fn save_config(&mut self) -> Result<(), ConfigError> {
        // Update timestamp
        self.config.data_sources.iter_mut().for_each(|ds| {
            ds.updated_at = chrono::Utc::now().to_rfc3339();
        });
        
        let content = serde_json::to_string_pretty(&self.config)?;
        fs::write(&self.config_path, content)?;
        Ok(())
    }
    
    /// Get current configuration
    pub fn get_config(&self) -> &AppConfig {
        &self.config
    }
    
    /// Get application settings
    pub fn get_settings(&self) -> &AppSettings {
        &self.config.settings
    }
    
    /// Update application settings
    pub fn update_settings(&mut self, settings: AppSettings) -> Result<(), ConfigError> {
        self.config.settings = settings;
        self.save_config()
    }
    
    /// Get a data source by ID
    pub fn get_data_source(&self, id: &str) -> Option<&DataSourceConfig> {
        self.config.data_sources.iter().find(|ds| ds.id == id)
    }
    
    /// Add a new data source
    pub fn add_data_source(&mut self, mut data_source: DataSourceConfig) -> Result<(), ConfigError> {
        // If this is the first data source, make it default
        if self.config.data_sources.is_empty() {
            data_source.is_default = true;
        }
        
        self.config.data_sources.push(data_source);
        self.save_config()
    }
    
    /// Update an existing data source
    pub fn update_data_source(&mut self, data_source: DataSourceConfig) -> Result<(), ConfigError> {
        let index = self.config.data_sources
            .iter()
            .position(|ds| ds.id == data_source.id)
            .ok_or(ConfigError::DataSourceNotFound(data_source.id.clone()))?;
        
        self.config.data_sources[index] = data_source;
        self.save_config()
    }
    
    /// Delete a data source
    pub fn delete_data_source(&mut self, id: &str) -> Result<(), ConfigError> {
        let index = self.config.data_sources
            .iter()
            .position(|ds| ds.id == id)
            .ok_or(ConfigError::DataSourceNotFound(id.to_string()))?;
        
        let was_default = self.config.data_sources[index].is_default;
        self.config.data_sources.remove(index);
        
        // If we deleted the default source, set a new one if any exist
        if was_default && !self.config.data_sources.is_empty() {
            self.config.data_sources[0].is_default = true;
        }
        
        self.save_config()
    }
    
    /// List all data sources
    pub fn list_data_sources(&self) -> &[DataSourceConfig] {
        &self.config.data_sources
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_config_manager_creation() {
        // This test will use the actual config directory
        // In a real test, you might want to use a temp directory
        let manager = ConfigManager::new();
        assert!(manager.is_ok());
    }
    
    #[test]
    fn test_default_config() {
        let config = AppConfig::default();
        assert_eq!(config.settings.theme, "light");
        assert!(config.data_sources.is_empty());
    }
}
