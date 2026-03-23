// Data source management module

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;
use crate::database::{DriverManager, DatabaseType, DatabaseConfig};
use crate::errors::DatabaseError;

/// Data source type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum DataSourceType {
    MySQL,
    TiDB,
    Oracle,
    Hive,
    Excel,
    Csv,
}

/// Data source configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataSource {
    pub id: String,
    pub name: String,
    pub source_type: DataSourceType,
    pub config: DataSourceConfig,
    pub is_default: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// Data source configuration variants
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DataSourceConfig {
    Database(DatabaseConfig),
    File(FileConfig),
}

/// File configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileConfig {
    pub path: String,
    pub encoding: Option<String>,
    pub has_header: Option<bool>,
}

/// Data source manager
pub struct DataSourceManager {
    driver_manager: Arc<DriverManager>,
    data_sources: HashMap<String, DataSource>,
}

impl DataSourceManager {
    /// Create a new data source manager
    pub fn new(driver_manager: Arc<DriverManager>) -> Self {
        Self {
            driver_manager,
            data_sources: HashMap::new(),
        }
    }
    
    /// Create a new data source
    pub fn create(&mut self, name: String, source_type: DataSourceType, config: DataSourceConfig) -> Result<DataSource, DatabaseError> {
        let id = Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();

        let data_source = DataSource {
            id: id.clone(),
            name,
            source_type,
            config,
            is_default: false,
            created_at: now.clone(),
            updated_at: now,
        };

        // Validate the data source configuration
        self.validate_data_source(&data_source)?;

        self.data_sources.insert(id.clone(), data_source.clone());

        Ok(data_source)
    }
    
    /// Update an existing data source
    pub fn update(&mut self, id: &str, name: Option<String>, config: Option<DataSourceConfig>) -> Result<DataSource, DatabaseError> {
        let data_source = self.data_sources.get_mut(id)
            .ok_or_else(|| DatabaseError::InvalidConfig("Data source not found".to_string()))?;

        let name_updated = name.is_some();
        let config_updated = config.is_some();

        if let Some(new_name) = name {
            data_source.name = new_name;
        }

        if let Some(new_config) = config {
            // Clone the data source before modifying to validate
            let temp_source = DataSource {
                id: data_source.id.clone(),
                name: data_source.name.clone(),
                source_type: data_source.source_type.clone(),
                config: new_config.clone(),
                is_default: data_source.is_default,
                created_at: data_source.created_at.clone(),
                updated_at: data_source.updated_at.clone(),
            };

            // Validate before updating - release the mutable borrow
            let _ = data_source;

            // Validate
            self.validate_data_source(&temp_source)?;

            // Get mutable reference again
            let data_source = self.data_sources.get_mut(id)
                .ok_or_else(|| DatabaseError::InvalidConfig("Data source not found".to_string()))?;

            data_source.config = new_config;
        }

        // Update timestamp if needed
        if name_updated || config_updated {
            let data_source = self.data_sources.get_mut(id)
                .ok_or_else(|| DatabaseError::InvalidConfig("Data source not found".to_string()))?;
            data_source.updated_at = chrono::Utc::now().to_rfc3339();
            return Ok(data_source.clone());
        }

        // Return cloned data source
        Ok(self.data_sources.get(id).unwrap().clone())
    }
    
    /// Delete a data source
    pub fn delete(&mut self, id: &str) -> Result<(), DatabaseError> {
        self.data_sources.remove(id)
            .ok_or_else(|| DatabaseError::InvalidConfig("Data source not found".to_string()))?;

        Ok(())
    }
    
    /// Get a data source by ID
    pub fn get(&self, id: &str) -> Option<DataSource> {
        self.data_sources.get(id).cloned()
    }
    
    /// List all data sources
    pub fn list(&self) -> Vec<DataSource> {
        self.data_sources.values().cloned().collect()
    }

    /// Get the driver manager
    pub fn driver_manager(&self) -> Arc<DriverManager> {
        self.driver_manager.clone()
    }
    
    /// Set a data source as default
    pub fn set_default(&mut self, id: &str) -> Result<(), DatabaseError> {
        // Unset all current defaults
        for data_source in self.data_sources.values_mut() {
            data_source.is_default = false;
        }

        // Set new default
        let data_source = self.data_sources.get_mut(id)
            .ok_or_else(|| DatabaseError::InvalidConfig("Data source not found".to_string()))?;

        data_source.is_default = true;

        Ok(())
    }
    
    /// Test a data source connection
    pub async fn test_connection(&self, id: &str) -> Result<String, DatabaseError> {
        let data_source = self.data_sources.get(id)
            .ok_or_else(|| DatabaseError::InvalidConfig("Data source not found".to_string()))?;
        
        match &data_source.config {
            DataSourceConfig::Database(db_config) => {
                let db_type = match db_config {
                    DatabaseConfig::MySQL { .. } => DatabaseType::MySQL,
                    DatabaseConfig::TiDB { .. } => DatabaseType::TiDB,
                    DatabaseConfig::Oracle { .. } => DatabaseType::Oracle,
                    DatabaseConfig::Hive { .. } => DatabaseType::Hive,
                };
                
                let driver = self.driver_manager.get_driver(db_type)?;
                driver.test_connection(db_config).await
            }
            DataSourceConfig::File(file_config) => {
                // Check if file exists
                if std::path::Path::new(&file_config.path).exists() {
                    Ok(format!("File data source accessible: {}", file_config.path))
                } else {
                    Err(DatabaseError::ConnectionError("File not found".to_string()))
                }
            }
        }
    }
    
    /// Validate a data source configuration
    fn validate_data_source(&self, data_source: &DataSource) -> Result<(), DatabaseError> {
        match &data_source.config {
            DataSourceConfig::Database(_) => {
                // Database configuration is validated by the driver
                Ok(())
            }
            DataSourceConfig::File(file_config) => {
                if file_config.path.is_empty() {
                    return Err(DatabaseError::InvalidConfig("File path is empty".to_string()));
                }
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_data_source_type_serialization() {
        let ds_type = DataSourceType::MySQL;
        let json = serde_json::to_string(&ds_type).unwrap();
        assert_eq!(json, "\"mysql\"");
    }
}
