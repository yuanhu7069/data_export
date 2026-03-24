// Hive database driver implementation
// Uses JDBC bridge to connect to Hive databases

use async_trait::async_trait;
use std::sync::Arc;
use crate::database::{DatabaseDriver, Connection, DatabaseConfig, QueryResult};
use crate::errors::DatabaseError;
use crate::jdbc::{JdbcBridge, jdbc_bridge::{JdbcConnection, JdbcResultSet}, JdbcError};
use std::path::PathBuf;

/// Get the lib directory path
/// Tries multiple locations to find the lib directory
fn get_lib_path() -> PathBuf {
    // Try current exe directory and its ancestors
    if let Ok(exe_path) = std::env::current_exe() {
        tracing::debug!("Current exe path: {:?}", exe_path);
        if let Some(exe_dir) = exe_path.parent() {
            // Check exe_dir/lib
            let lib_path = exe_dir.join("lib");
            tracing::debug!("Checking: {:?}", lib_path);
            if lib_path.exists() {
                tracing::info!("Found lib directory at: {:?}", lib_path);
                return lib_path;
            }
            
            // Check exe_dir/../lib (for development: src-tauri/target/debug -> src-tauri/target)
            if let Some(parent) = exe_dir.parent() {
                let lib_path = parent.join("lib");
                tracing::debug!("Checking: {:?}", lib_path);
                if lib_path.exists() {
                    tracing::info!("Found lib directory at: {:?}", lib_path);
                    return lib_path;
                }
                
                // Check exe_dir/../../lib (src-tauri/target -> src-tauri)
                if let Some(grandparent) = parent.parent() {
                    let lib_path = grandparent.join("lib");
                    tracing::debug!("Checking: {:?}", lib_path);
                    if lib_path.exists() {
                        tracing::info!("Found lib directory at: {:?}", lib_path);
                        return lib_path;
                    }
                    
                    // Check exe_dir/../../../lib (src-tauri -> project root)
                    if let Some(great_grandparent) = grandparent.parent() {
                        let lib_path = great_grandparent.join("lib");
                        tracing::debug!("Checking: {:?}", lib_path);
                        if lib_path.exists() {
                            tracing::info!("Found lib directory at: {:?}", lib_path);
                            return lib_path;
                        }
                    }
                }
            }
        }
    }
    
    // Try current working directory
    let lib_path = PathBuf::from("./lib");
    tracing::debug!("Checking: {:?}", lib_path);
    if lib_path.exists() {
        tracing::info!("Found lib directory at: {:?}", lib_path);
        return lib_path;
    }
    
    // Try parent of current working directory
    if let Ok(cwd) = std::env::current_dir() {
        tracing::debug!("Current working directory: {:?}", cwd);
        if let Some(parent) = cwd.parent() {
            let lib_path = parent.join("lib");
            tracing::debug!("Checking: {:?}", lib_path);
            if lib_path.exists() {
                tracing::info!("Found lib directory at: {:?}", lib_path);
                return lib_path;
            }
        }
    }
    
    // Fallback to default
    tracing::warn!("Could not find lib directory, using fallback: ./lib");
    PathBuf::from("./lib")
}

/// Convert JDBC error to DatabaseError
fn convert_jdbc_error(err: JdbcError) -> DatabaseError {
    match err {
        JdbcError::Connection(msg) => DatabaseError::ConnectionError(msg),
        JdbcError::Query(msg) => DatabaseError::QueryError(msg),
        JdbcError::ClassNotFound(msg) => DatabaseError::InvalidConfig(msg),
        _ => DatabaseError::ConnectionError(err.to_string()),
    }
}

/// Hive driver implementation
pub struct HiveDriver {
    jdbc_bridge: Arc<JdbcBridge>,
}

impl HiveDriver {
    /// Create a new Hive driver with default lib path
    pub fn new() -> Result<Self, DatabaseError> {
        Self::with_lib_path(get_lib_path())
    }

    /// Create a new Hive driver with custom lib path
    pub fn with_lib_path(lib_path: PathBuf) -> Result<Self, DatabaseError> {
        let jdbc_bridge = Arc::new(JdbcBridge::new(lib_path));

        // Initialize JDBC bridge
        jdbc_bridge.init()
            .map_err(|e| DatabaseError::ConnectionError(e.to_string()))?;

        Ok(Self { jdbc_bridge })
    }

    /// Build JDBC connection URL for Hive
    fn build_connection_url(host: &str, port: u16, database: &str) -> String {
        format!("jdbc:hive2://{}:{}/{}", host, port, database)
    }
}

#[async_trait]
impl DatabaseDriver for HiveDriver {
    async fn connect(&self, config: &DatabaseConfig) -> Result<Box<dyn Connection>, DatabaseError> {
        if let DatabaseConfig::Hive {
            host,
            port,
            database,
            username,
            password,
        } = config
        {
            let url = Self::build_connection_url(host, *port, database);
            let driver_class = "org.apache.hive.jdbc.HiveDriver";

            let jdbc_conn = self.jdbc_bridge
                .connect(driver_class, &url, username, password)
                .map_err(convert_jdbc_error)?;
            
            Ok(Box::new(HiveConnection::new(
                jdbc_conn,
                Arc::clone(&self.jdbc_bridge),
                url,
            )))
        } else {
            Err(DatabaseError::InvalidConfig("Expected Hive configuration".to_string()))
        }
    }
    
    async fn test_connection(&self, config: &DatabaseConfig) -> Result<String, DatabaseError> {
        let mut conn = self.connect(config).await?;
        
        // Execute a simple query to test connection
        let _result = conn.execute_query("SELECT 1").await?;
        
        Ok("Hive connection successful".to_string())
    }
    
    fn driver_name(&self) -> &str {
        "Hive JDBC Driver"
    }
}

/// Hive connection wrapper
pub struct HiveConnection {
    jdbc_conn: JdbcConnection,
    jdbc_bridge: Arc<JdbcBridge>,
    url: String,
}

impl HiveConnection {
    /// Create a new Hive connection
    pub fn new(jdbc_conn: JdbcConnection, jdbc_bridge: Arc<JdbcBridge>, url: String) -> Self {
        Self {
            jdbc_conn,
            jdbc_bridge,
            url,
        }
    }

    /// Parse JDBC result set to QueryResult
    fn parse_result_set(result_set: &JdbcResultSet) -> QueryResult {
        let rows: Vec<Vec<serde_json::Value>> = result_set
            .rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|value| {
                        // Try to parse as different types
                        if let Ok(num) = value.parse::<i64>() {
                            serde_json::Value::Number(num.into())
                        } else if let Ok(num) = value.parse::<f64>() {
                            serde_json::Value::Number(serde_json::Number::from_f64(num).unwrap())
                        } else if value.eq_ignore_ascii_case("true") {
                            serde_json::Value::Bool(true)
                        } else if value.eq_ignore_ascii_case("false") {
                            serde_json::Value::Bool(false)
                        } else if value.is_empty() || value == "NULL" {
                            serde_json::Value::Null
                        } else {
                            serde_json::Value::String(value.clone())
                        }
                    })
                    .collect()
            })
            .collect();

        QueryResult {
            columns: result_set.columns.clone(),
            rows,
            row_count: result_set.rows.len(),
        }
    }
}

#[async_trait]
impl Connection for HiveConnection {
    async fn execute_query(&mut self, sql: &str) -> Result<QueryResult, DatabaseError> {
        tracing::debug!("Executing Hive query: {}", sql);

        // Execute query through JDBC bridge
        let result_set = self.jdbc_bridge
            .execute_query(&self.jdbc_conn, sql)
            .map_err(convert_jdbc_error)?;

        // Parse JDBC result set to QueryResult
        Ok(Self::parse_result_set(&result_set))
    }
    
    async fn execute_update(&mut self, sql: &str) -> Result<u64, DatabaseError> {
        tracing::debug!("Executing Hive update: {}", sql);

        // Execute update through JDBC bridge
        // This would call jdbc_bridge.execute_update()
        // For now, return a placeholder value
        // In a real implementation, this would use Statement.executeUpdate()
        // and return the affected row count

        tracing::warn!("Hive update not fully implemented - returning placeholder value");
        Ok(0)
    }
    
    async fn is_connected(&self) -> bool {
        self.jdbc_conn.is_connected()
    }
    
    async fn close(&self) -> Result<(), DatabaseError> {
        tracing::info!("Closing Hive connection to {}", self.url);
        // Close JDBC connection through bridge
        // jdbc_bridge.close(&self.jdbc_conn)
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_hive_driver_creation() {
        // This test requires lib directory with Hive JDBC jar
        // For now, just verify compilation
        let driver = HiveDriver::new();
        // Result depends on jar presence
        let _ = driver;
    }
    
    #[test]
    fn test_connection_url_building() {
        let url = HiveDriver::build_connection_url("localhost", 10000, "default");
        assert_eq!(url, "jdbc:hive2://localhost:10000/default");
    }
}
