// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod config;
mod crypto;
mod logging;
mod errors;
mod database;
mod jdbc;
mod fileio;
mod datasource;

use std::sync::{Arc, Mutex};

fn main() {
    // Initialize logger
    let logger = logging::Logger::new().expect("Failed to create logger");
    logger.init();
    
    // Initialize config manager
    let config_manager = Mutex::new(config::ConfigManager::new()
        .expect("Failed to create config manager"));
    
    // Initialize crypto service
    let crypto_service = crypto::CryptoService::new();
    
    // Initialize driver manager
    let mut driver_manager = database::DriverManager::new();

    // Register database drivers
    driver_manager.register(
        database::DatabaseType::MySQL,
        Arc::new(database::mysql::MySQLDriver::new())
    );

    driver_manager.register(
        database::DatabaseType::TiDB,
        Arc::new(database::tidb::TiDBDriver::new())
    );

    // Register Oracle and Hive drivers (may fail if JAR files are missing)
    if let Ok(oracle_driver) = database::oracle::OracleDriver::new() {
        driver_manager.register(
            database::DatabaseType::Oracle,
            Arc::new(oracle_driver)
        );
    } else {
        tracing::warn!("Failed to initialize Oracle driver - JDBC JAR file may be missing");
    }

    if let Ok(hive_driver) = database::hive::HiveDriver::new() {
        driver_manager.register(
            database::DatabaseType::Hive,
            Arc::new(hive_driver)
        );
    } else {
        tracing::warn!("Failed to initialize Hive driver - JDBC JAR file may be missing");
    }

    let driver_manager = Arc::new(driver_manager);

    // Initialize data source manager
    let data_source_manager = Mutex::new(datasource::DataSourceManager::new(driver_manager.clone()));

    // Load existing data sources from config
    {
        let config_manager_guard = config_manager.lock()
            .expect("Failed to acquire config manager lock");

        let config = config_manager_guard.get_config();

        let mut data_source_manager_guard = data_source_manager.lock()
            .expect("Failed to acquire data source manager lock");

        for ds_config in &config.data_sources {
            let source_type = match ds_config.source_type {
                config::types::DataSourceType::MySQL => datasource::DataSourceType::MySQL,
                config::types::DataSourceType::TiDB => datasource::DataSourceType::TiDB,
                config::types::DataSourceType::Oracle => datasource::DataSourceType::Oracle,
                config::types::DataSourceType::Hive => datasource::DataSourceType::Hive,
                config::types::DataSourceType::Excel => datasource::DataSourceType::Excel,
                config::types::DataSourceType::CSV => datasource::DataSourceType::Csv,
            };

            let ds_config_type = match &ds_config.config {
                config::types::DataSourceConnectionConfig::MySQL { host, port, database, username, password } => {
                    datasource::DataSourceConfig::Database(
                        database::DatabaseConfig::MySQL {
                            host: host.clone(),
                            port: *port,
                            database: database.clone(),
                            username: username.clone(),
                            password: password.clone()
                        }
                    )
                }
                config::types::DataSourceConnectionConfig::TiDB { host, port, database, username, password } => {
                    datasource::DataSourceConfig::Database(
                        database::DatabaseConfig::TiDB {
                            host: host.clone(),
                            port: *port,
                            database: database.clone(),
                            username: username.clone(),
                            password: password.clone()
                        }
                    )
                }
                config::types::DataSourceConnectionConfig::Oracle { host, port, service_name, username, password } => {
                    datasource::DataSourceConfig::Database(
                        database::DatabaseConfig::Oracle {
                            host: host.clone(),
                            port: *port,
                            service_name: service_name.clone(),
                            username: username.clone(),
                            password: password.clone()
                        }
                    )
                }
                config::types::DataSourceConnectionConfig::Hive { host, port, database, username, password } => {
                    datasource::DataSourceConfig::Database(
                        database::DatabaseConfig::Hive {
                            host: host.clone(),
                            port: *port,
                            database: database.clone(),
                            username: username.clone(),
                            password: password.clone()
                        }
                    )
                }
                config::types::DataSourceConnectionConfig::Excel { file_path } => {
                    datasource::DataSourceConfig::File(
                        datasource::FileConfig {
                            path: file_path.clone(),
                            encoding: None,
                            has_header: None,
                        }
                    )
                }
                config::types::DataSourceConnectionConfig::CSV { file_path, delimiter, has_header } => {
                    datasource::DataSourceConfig::File(
                        datasource::FileConfig {
                            path: file_path.clone(),
                            encoding: Some(delimiter.clone()),
                            has_header: Some(*has_header),
                        }
                    )
                }
            };

            if let Err(e) = data_source_manager_guard.create(
                ds_config.name.clone(),
                source_type,
                ds_config_type
            ) {
                tracing::warn!("Failed to load data source '{}': {}", ds_config.name, e);
            }
        }
    }
    
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(config_manager)
        .manage(logger)
        .manage(crypto_service)
        .manage(driver_manager)
        .manage(data_source_manager)
        .invoke_handler(tauri::generate_handler![
            commands::common::hello_world,
            commands::common::ping,
            commands::get_app_config,
            commands::update_app_config,
            commands::export_config,
            commands::import_config,
            commands::get_app_settings,
            commands::update_app_settings,
            commands::get_logs,
            commands::clear_logs,
            commands::get_log_files,
            commands::create_data_source,
            commands::update_data_source,
            commands::delete_data_source,
            commands::get_data_source,
            commands::list_data_sources,
            commands::test_connection,
            commands::set_default_data_source,
            commands::execute_export_to_database,
            commands::get_target_tables,
            commands::execute_export_to_file,
            commands::get_export_history,
            commands::clear_export_history,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
