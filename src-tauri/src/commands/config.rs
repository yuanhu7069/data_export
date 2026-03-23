// Configuration management commands

use tauri::State;
use serde::{Deserialize, Serialize};
use crate::config::ConfigManager;
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: String,
    pub language: String,
    pub auto_save: bool,
    pub save_interval: u32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "light".to_string(),
            language: "zh-CN".to_string(),
            auto_save: true,
            save_interval: 300,
        }
    }
}

/// Get application configuration
#[tauri::command]
pub async fn get_app_config(
    config_manager: State<'_, Mutex<ConfigManager>>,
) -> Result<serde_json::Value, String> {
    let manager = config_manager.lock()
        .map_err(|e| format!("Failed to acquire lock: {}", e))?;

    serde_json::to_value(manager.get_config())
        .map_err(|e| e.to_string())
}

/// Update application configuration
#[tauri::command]
pub async fn update_app_config(
    _config: serde_json::Value,
    _config_manager: State<'_, Mutex<ConfigManager>>,
) -> Result<(), String> {
    // For now, this is a placeholder
    // In a real implementation, you would update the config and save it
    Ok(())
}

/// Export configuration as JSON string
#[tauri::command]
pub async fn export_config(
    config_manager: State<'_, Mutex<ConfigManager>>,
) -> Result<String, String> {
    let manager = config_manager.lock()
        .map_err(|e| format!("Failed to acquire lock: {}", e))?;
    serde_json::to_string(manager.get_config())
        .map_err(|e| e.to_string())
}

/// Import configuration from JSON string
#[tauri::command]
pub async fn import_config(
    _json: String,
    _config_manager: State<'_, Mutex<ConfigManager>>,
) -> Result<(), String> {
    // For now, this is a placeholder
    // In a real implementation, this would parse the JSON and update the config
    Ok(())
}

/// Get application settings
#[tauri::command]
pub async fn get_app_settings(
    config_manager: State<'_, Mutex<ConfigManager>>,
) -> Result<AppSettings, String> {
    let _manager = config_manager.lock()
        .map_err(|e| format!("Failed to acquire lock: {}", e))?;
    // For now, return default settings
    // In a real implementation, this would read from config manager
    Ok(AppSettings::default())
}

/// Update application settings
#[tauri::command]
pub async fn update_app_settings(
    _settings: AppSettings,
    _config_manager: State<'_, Mutex<ConfigManager>>,
) -> Result<(), String> {
    // For now, this is a placeholder
    // In a real implementation, this would update settings in config manager
    Ok(())
}
