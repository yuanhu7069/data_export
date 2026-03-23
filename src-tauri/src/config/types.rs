// Configuration data types

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub settings: AppSettings,
    pub data_sources: Vec<DataSourceConfig>,
}

/// Application settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: String, // "light" or "dark"
    pub auto_save: bool,
    pub max_history_size: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_settings: Option<HashMap<String, serde_json::Value>>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "light".to_string(),
            auto_save: true,
            max_history_size: 100,
            custom_settings: None,
        }
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            settings: AppSettings::default(),
            data_sources: Vec::new(),
        }
    }
}

/// Data source configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataSourceConfig {
    pub id: String,
    pub name: String,
    pub source_type: DataSourceType,
    pub config: DataSourceConnectionConfig,
    pub is_default: bool,
    pub created_at: String, // ISO 8601 timestamp
    pub updated_at: String, // ISO 8601 timestamp
}

/// Data source type
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum DataSourceType {
    #[serde(rename = "mysql")]
    MySQL,
    #[serde(rename = "tidb")]
    TiDB,
    #[serde(rename = "oracle")]
    Oracle,
    #[serde(rename = "hive")]
    Hive,
    #[serde(rename = "excel")]
    Excel,
    #[serde(rename = "csv")]
    CSV,
}

/// Data source connection configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "source_type")]
pub enum DataSourceConnectionConfig {
    #[serde(rename = "mysql")]
    MySQL { host: String, port: u16, database: String, username: String, password: String },
    #[serde(rename = "tidb")]
    TiDB { host: String, port: u16, database: String, username: String, password: String },
    #[serde(rename = "oracle")]
    Oracle { host: String, port: u16, service_name: String, username: String, password: String },
    #[serde(rename = "hive")]
    Hive { host: String, port: u16, database: String, username: String, password: String },
    #[serde(rename = "excel")]
    Excel { file_path: String },
    #[serde(rename = "csv")]
    CSV { file_path: String, delimiter: String, has_header: bool },
}

impl DataSourceConfig {
    pub fn new(
        name: String,
        source_type: DataSourceType,
        config: DataSourceConnectionConfig,
    ) -> Self {
        let id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();
        Self {
            id,
            name,
            source_type,
            config,
            is_default: false,
            created_at: now.clone(),
            updated_at: now,
        }
    }
}
