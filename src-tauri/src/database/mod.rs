// Database driver trait and related types

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use crate::errors::DatabaseError;

pub mod hive;
pub mod mysql;
pub mod tidb;
pub mod oracle;

/// Query result from database
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub row_count: usize,
}

impl QueryResult {
    pub fn new(columns: Vec<String>, rows: Vec<Vec<serde_json::Value>>) -> Self {
        let row_count = rows.len();
        Self {
            columns,
            rows,
            row_count,
        }
    }
    
    /// Get a row as a map (column name -> value)
    pub fn get_row_as_map(&self, row_index: usize) -> Option<HashMap<String, serde_json::Value>> {
        if row_index >= self.rows.len() {
            return None;
        }
        
        let row = &self.rows[row_index];
        let mut map = HashMap::new();
        
        for (i, column) in self.columns.iter().enumerate() {
            if i < row.len() {
                map.insert(column.clone(), row[i].clone());
            }
        }
        
        Some(map)
    }
}

/// Database connection configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum DatabaseConfig {
    #[serde(rename = "mysql")]
    MySQL {
        host: String,
        port: u16,
        database: String,
        username: String,
        password: String,
    },
    #[serde(rename = "tidb")]
    TiDB {
        host: String,
        port: u16,
        database: String,
        username: String,
        password: String,
    },
    #[serde(rename = "oracle")]
    Oracle {
        host: String,
        port: u16,
        service_name: String,
        username: String,
        password: String,
    },
    #[serde(rename = "hive")]
    Hive {
        host: String,
        port: u16,
        database: String,
        username: String,
        password: String,
    },
}

/// Database connection trait
#[async_trait]
pub trait Connection: Send + Sync {
    /// Execute a query and return results
    async fn execute_query(&mut self, sql: &str) -> Result<QueryResult, DatabaseError>;

    /// Execute an update/insert/delete and return affected rows
    async fn execute_update(&mut self, sql: &str) -> Result<u64, DatabaseError>;

    /// Check if connection is alive
    async fn is_connected(&self) -> bool;

    /// Close the connection
    async fn close(&self) -> Result<(), DatabaseError>;
}

/// Database driver trait
#[async_trait]
pub trait DatabaseDriver: Send + Sync {
    /// Connect to database using given configuration
    async fn connect(&self, config: &DatabaseConfig) -> Result<Box<dyn Connection>, DatabaseError>;
    
    /// Test if configuration is valid
    async fn test_connection(&self, config: &DatabaseConfig) -> Result<String, DatabaseError>;
    
    /// Get driver name
    fn driver_name(&self) -> &str;
}

/// Database driver type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DatabaseType {
    MySQL,
    TiDB,
    Oracle,
    Hive,
}

impl DatabaseType {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "mysql" => Some(DatabaseType::MySQL),
            "tidb" => Some(DatabaseType::TiDB),
            "oracle" => Some(DatabaseType::Oracle),
            "hive" => Some(DatabaseType::Hive),
            _ => None,
        }
    }
    
    pub fn as_str(&self) -> &str {
        match self {
            DatabaseType::MySQL => "mysql",
            DatabaseType::TiDB => "tidb",
            DatabaseType::Oracle => "oracle",
            DatabaseType::Hive => "hive",
        }
    }
}

/// Database driver manager
/// Manages registration and retrieval of database drivers
pub struct DriverManager {
    drivers: HashMap<DatabaseType, Arc<dyn DatabaseDriver>>,
}

impl DriverManager {
    /// Create a new driver manager
    pub fn new() -> Self {
        Self {
            drivers: HashMap::new(),
        }
    }
    
    /// Register a database driver
    pub fn register(&mut self, db_type: DatabaseType, driver: Arc<dyn DatabaseDriver>) {
        tracing::info!("Registering {} driver", db_type.as_str());
        self.drivers.insert(db_type, driver);
    }
    
    /// Get a registered driver by type
    pub fn get_driver(&self, db_type: DatabaseType) -> Result<Arc<dyn DatabaseDriver>, DatabaseError> {
        self.drivers
            .get(&db_type)
            .cloned()
            .ok_or_else(|| DatabaseError::DriverNotFound(db_type.as_str().to_string()))
    }
    
    /// Check if a driver is registered
    pub fn has_driver(&self, db_type: DatabaseType) -> bool {
        self.drivers.contains_key(&db_type)
    }
    
    /// Get list of registered driver types
    pub fn registered_types(&self) -> Vec<DatabaseType> {
        self.drivers.keys().copied().collect()
    }
}

impl Default for DriverManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_database_type_from_str() {
        assert_eq!(DatabaseType::from_str("mysql"), Some(DatabaseType::MySQL));
        assert_eq!(DatabaseType::from_str("TiDB"), Some(DatabaseType::TiDB));
        assert_eq!(DatabaseType::from_str("Oracle"), Some(DatabaseType::Oracle));
        assert_eq!(DatabaseType::from_str("Hive"), Some(DatabaseType::Hive));
        assert_eq!(DatabaseType::from_str("invalid"), None);
    }
    
    #[test]
    fn test_database_type_as_str() {
        assert_eq!(DatabaseType::MySQL.as_str(), "mysql");
        assert_eq!(DatabaseType::TiDB.as_str(), "tidb");
        assert_eq!(DatabaseType::Oracle.as_str(), "oracle");
        assert_eq!(DatabaseType::Hive.as_str(), "hive");
    }
    
    #[test]
    fn test_driver_manager_creation() {
        let manager = DriverManager::new();
        assert!(!manager.has_driver(DatabaseType::Hive));
    }
}
