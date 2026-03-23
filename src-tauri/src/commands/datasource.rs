// Data source management commands

use tauri::State;
use std::sync::Mutex;
use crate::datasource::{DataSourceManager, DataSource, DataSourceType, DataSourceConfig};
use crate::config::ConfigManager;
use crate::config::types::{DataSourceConfig as ConfigDataSourceConfig, DataSourceConnectionConfig as ConfigConnectionConfig, DataSourceType as ConfigDataSourceType};

/// Create a new data source
#[tauri::command]
pub async fn create_data_source(
    name: String,
    source_type: String,
    config: DataSourceConfig,
    data_source_manager: State<'_, Mutex<DataSourceManager>>,
    config_manager: State<'_, Mutex<ConfigManager>>,
) -> Result<DataSource, String> {
    let ds_type = match source_type.to_lowercase().as_str() {
        "mysql" => DataSourceType::MySQL,
        "tidb" => DataSourceType::TiDB,
        "oracle" => DataSourceType::Oracle,
        "hive" => DataSourceType::Hive,
        "excel" => DataSourceType::Excel,
        "csv" => DataSourceType::Csv,
        _ => return Err(format!("Invalid data source type: {}", source_type)),
    };

    let mut manager = data_source_manager.lock()
        .map_err(|e| format!("Failed to acquire lock: {}", e))?;

    let data_source = manager.create(name.clone(), ds_type, config)
        .map_err(|e| e.to_string())?;

    // Save to config
    save_data_source_to_config(&data_source, &config_manager)
        .map_err(|e| format!("Failed to save to config: {}", e))?;

    Ok(data_source)
}

/// Update an existing data source
#[tauri::command]
pub async fn update_data_source(
    id: String,
    name: Option<String>,
    config: Option<DataSourceConfig>,
    data_source_manager: State<'_, Mutex<DataSourceManager>>,
) -> Result<DataSource, String> {
    let mut manager = data_source_manager.lock()
        .map_err(|e| format!("Failed to acquire lock: {}", e))?;
    
    manager.update(&id, name, config)
        .map_err(|e| e.to_string())
}

/// Delete a data source
#[tauri::command]
pub async fn delete_data_source(
    id: String,
    data_source_manager: State<'_, Mutex<DataSourceManager>>,
    config_manager: State<'_, Mutex<ConfigManager>>,
) -> Result<(), String> {
    let mut manager = data_source_manager.lock()
        .map_err(|e| format!("Failed to acquire lock: {}", e))?;

    manager.delete(&id)
        .map_err(|e| e.to_string())?;

    // Remove from config
    let mut config_mgr = config_manager.lock()
        .map_err(|e| format!("Failed to acquire config manager lock: {}", e))?;

    config_mgr.delete_data_source(&id)
        .map_err(|e| format!("Failed to delete from config: {}", e))?;

    Ok(())
}

/// Get a data source by ID
#[tauri::command]
pub async fn get_data_source(
    id: String,
    data_source_manager: State<'_, Mutex<DataSourceManager>>,
) -> Result<DataSource, String> {
    let manager = data_source_manager.lock()
        .map_err(|e| format!("Failed to acquire lock: {}", e))?;
    
    manager.get(&id)
        .ok_or_else(|| "Data source not found".to_string())
}

/// List all data sources
#[tauri::command]
pub async fn list_data_sources(
    data_source_manager: State<'_, Mutex<DataSourceManager>>,
) -> Result<Vec<DataSource>, String> {
    let manager = data_source_manager.lock()
        .map_err(|e| format!("Failed to acquire lock: {}", e))?;
    
    Ok(manager.list())
}

/// Test a data source connection
#[tauri::command]
pub async fn test_connection(
    id: String,
    data_source_manager: State<'_, Mutex<DataSourceManager>>,
) -> Result<String, String> {
    // Get the data source while holding the lock
    let data_source = {
        let manager = data_source_manager.lock()
            .map_err(|e| format!("Failed to acquire lock: {}", e))?;

        manager.get(&id)
            .ok_or_else(|| "Data source not found".to_string())?
    };

    // Test connection without holding the lock (so the future is Send)
    match data_source.config {
        crate::datasource::DataSourceConfig::Database(db_config) => {
            // Determine database type
            let db_type = match &db_config {
                crate::database::DatabaseConfig::MySQL { .. } => crate::database::DatabaseType::MySQL,
                crate::database::DatabaseConfig::TiDB { .. } => crate::database::DatabaseType::TiDB,
                crate::database::DatabaseConfig::Oracle { .. } => crate::database::DatabaseType::Oracle,
                crate::database::DatabaseConfig::Hive { .. } => crate::database::DatabaseType::Hive,
            };

            // Re-acquire lock to get driver manager
            let driver_manager = {
                let manager = data_source_manager.lock()
                    .map_err(|e| format!("Failed to acquire lock: {}", e))?;
                manager.driver_manager()
            };

            // Get driver and test connection
            let driver = driver_manager.get_driver(db_type)
                .map_err(|e| format!("Failed to get driver: {}", e))?;

            driver.test_connection(&db_config).await
                .map_err(|e| format!("Connection test failed: {}", e))
        }
        crate::datasource::DataSourceConfig::File(file_config) => {
            if std::path::Path::new(&file_config.path).exists() {
                Ok(format!("File data source accessible: {}", file_config.path))
            } else {
                Err("File not found".to_string())
            }
        }
    }
}

/// Helper function to save a data source to config
fn save_data_source_to_config(
    data_source: &DataSource,
    config_manager: &State<'_, Mutex<ConfigManager>>,
) -> Result<(), String> {
    let mut manager = config_manager.lock()
        .map_err(|e| format!("Failed to acquire config manager lock: {}", e))?;

    let config_ds_config = convert_to_config_data_source(data_source);

    manager.add_data_source(config_ds_config)
        .map_err(|e| format!("Failed to add data source to config: {}", e))?;

    Ok(())
}

/// Helper function to convert DataSource to ConfigDataSourceConfig
fn convert_to_config_data_source(
    ds: &DataSource,
) -> ConfigDataSourceConfig {
    let source_type = match ds.source_type {
        DataSourceType::MySQL => ConfigDataSourceType::MySQL,
        DataSourceType::TiDB => ConfigDataSourceType::TiDB,
        DataSourceType::Oracle => ConfigDataSourceType::Oracle,
        DataSourceType::Hive => ConfigDataSourceType::Hive,
        DataSourceType::Excel => ConfigDataSourceType::Excel,
        DataSourceType::Csv => ConfigDataSourceType::CSV,
    };

    let config = match &ds.config {
        crate::datasource::DataSourceConfig::Database(db_config) => {
            match db_config {
                crate::database::DatabaseConfig::MySQL { host, port, database, username, password } => {
                    ConfigConnectionConfig::MySQL {
                        host: host.clone(),
                        port: *port,
                        database: database.clone(),
                        username: username.clone(),
                        password: password.clone(),
                    }
                }
                crate::database::DatabaseConfig::TiDB { host, port, database, username, password } => {
                    ConfigConnectionConfig::TiDB {
                        host: host.clone(),
                        port: *port,
                        database: database.clone(),
                        username: username.clone(),
                        password: password.clone(),
                    }
                }
                crate::database::DatabaseConfig::Oracle { host, port, service_name, username, password } => {
                    ConfigConnectionConfig::Oracle {
                        host: host.clone(),
                        port: *port,
                        service_name: service_name.clone(),
                        username: username.clone(),
                        password: password.clone(),
                    }
                }
                crate::database::DatabaseConfig::Hive { host, port, database, username, password } => {
                    ConfigConnectionConfig::Hive {
                        host: host.clone(),
                        port: *port,
                        database: database.clone(),
                        username: username.clone(),
                        password: password.clone(),
                    }
                }
            }
        }
        crate::datasource::DataSourceConfig::File(file_config) => {
            match ds.source_type {
                DataSourceType::Excel => {
                    ConfigConnectionConfig::Excel {
                        file_path: file_config.path.clone(),
                    }
                }
                DataSourceType::Csv => {
                    ConfigConnectionConfig::CSV {
                        file_path: file_config.path.clone(),
                        delimiter: file_config.encoding.clone().unwrap_or_else(|| ",".to_string()),
                        has_header: file_config.has_header.unwrap_or(true),
                    }
                }
                _ => {
                    // Default to CSV for other file types
                    ConfigConnectionConfig::CSV {
                        file_path: file_config.path.clone(),
                        delimiter: file_config.encoding.clone().unwrap_or_else(|| ",".to_string()),
                        has_header: file_config.has_header.unwrap_or(true),
                    }
                }
            }
        }
    };

    ConfigDataSourceConfig {
        id: ds.id.clone(),
        name: ds.name.clone(),
        source_type,
        config,
        is_default: ds.is_default,
        created_at: ds.created_at.clone(),
        updated_at: ds.updated_at.clone(),
    }
}

/// Set a data source as default
#[tauri::command]
pub async fn set_default_data_source(
    id: String,
    data_source_manager: State<'_, Mutex<DataSourceManager>>,
) -> Result<(), String> {
    let mut manager = data_source_manager.lock()
        .map_err(|e| format!("Failed to acquire lock: {}", e))?;
    
    manager.set_default(&id)
        .map_err(|e| e.to_string())
}
