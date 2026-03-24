// Oracle database driver implementation
// Uses JDBC bridge to connect to Oracle databases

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

/// Oracle driver implementation
pub struct OracleDriver {
    jdbc_bridge: Arc<JdbcBridge>,
}

impl OracleDriver {
    /// Create a new Oracle driver with default lib path
    pub fn new() -> Result<Self, DatabaseError> {
        Self::with_lib_path(get_lib_path())
    }

    /// Create a new Oracle driver with custom lib path
    pub fn with_lib_path(lib_path: PathBuf) -> Result<Self, DatabaseError> {
        let jdbc_bridge = Arc::new(JdbcBridge::new(lib_path));

        // Initialize JDBC bridge
        jdbc_bridge.init()
            .map_err(|e| DatabaseError::ConnectionError(e.to_string()))?;

        Ok(Self { jdbc_bridge })
    }
    
    /// Build JDBC connection URL for Oracle
    fn build_connection_url(host: &str, port: u16, service_name: &str) -> String {
        format!(
            "jdbc:oracle:thin:@//{}:{}/{}",
            host, port, service_name
        )
    }
    
    /// Convert JDBC error to DatabaseError
    fn convert_jdbc_error(err: JdbcError) -> DatabaseError {
        match err {
            JdbcError::Connection(msg) => DatabaseError::ConnectionError(msg),
            JdbcError::Query(msg) => DatabaseError::QueryError(msg),
            JdbcError::ClassNotFound(msg) => DatabaseError::InvalidConfig(msg),
            JdbcError::JavaException(msg) => DatabaseError::QueryError(format!("Java exception: {}", msg)),
            _ => DatabaseError::ConnectionError(err.to_string()),
        }
    }
}

#[async_trait]
impl DatabaseDriver for OracleDriver {
    async fn connect(&self, config: &DatabaseConfig) -> Result<Box<dyn Connection>, DatabaseError> {
        if let DatabaseConfig::Oracle {
            host,
            port,
            service_name,
            username,
            password,
        } = config
        {
            let url = Self::build_connection_url(host, *port, service_name);
            let driver_class = "oracle.jdbc.driver.OracleDriver";
            
            let jdbc_conn = self.jdbc_bridge
                .connect(driver_class, &url, username, password)
                .map_err(Self::convert_jdbc_error)?;
            
            Ok(Box::new(OracleConnection {
                jdbc_conn,
                jdbc_bridge: Arc::clone(&self.jdbc_bridge),
                url: url.clone(),
            }))
        } else {
            Err(DatabaseError::InvalidConfig("Expected Oracle configuration".to_string()))
        }
    }
    
    async fn test_connection(&self, config: &DatabaseConfig) -> Result<String, DatabaseError> {
        let mut conn = self.connect(config).await?;
        
        // Execute a simple query to test connection
        let _result = conn.execute_query("SELECT 1 FROM DUAL").await?;
        
        Ok("Oracle connection successful".to_string())
    }
    
    fn driver_name(&self) -> &str {
        "Oracle JDBC Driver"
    }
}

/// Oracle connection wrapper
pub struct OracleConnection {
    jdbc_conn: JdbcConnection,
    jdbc_bridge: Arc<JdbcBridge>,
    url: String,
}

impl OracleConnection {
    /// Parse JDBC result set to QueryResult
    fn parse_result_set(result_set: &JdbcResultSet) -> QueryResult {
        let rows: Vec<Vec<serde_json::Value>> = result_set
            .rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|value| {
                        // Handle NULL
                        if value.is_empty() || value == "NULL" {
                            return serde_json::Value::Null;
                        }
                        
                        // Try to parse as different types
                        // Oracle NUMBER type can be integer or decimal
                        if let Ok(num) = value.parse::<i64>() {
                            serde_json::Value::Number(num.into())
                        } else if let Ok(num) = value.parse::<f64>() {
                            // For high precision numbers, keep as string to avoid precision loss
                            if value.len() > 15 {
                                serde_json::Value::String(value.clone())
                            } else if let Some(n) = serde_json::Number::from_f64(num) {
                                serde_json::Value::Number(n)
                            } else {
                                serde_json::Value::String(value.clone())
                            }
                        } else if value.eq_ignore_ascii_case("true") {
                            serde_json::Value::Bool(true)
                        } else if value.eq_ignore_ascii_case("false") {
                            serde_json::Value::Bool(false)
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
impl Connection for OracleConnection {
    async fn execute_query(&mut self, sql: &str) -> Result<QueryResult, DatabaseError> {
        tracing::debug!("Executing Oracle query: {}", sql);
        
        // Execute query through JDBC bridge
        let result_set = self.jdbc_bridge
            .execute_query(&self.jdbc_conn, sql)
            .map_err(OracleDriver::convert_jdbc_error)?;
        
        // Parse JDBC result set to QueryResult
        Ok(Self::parse_result_set(&result_set))
    }
    
    async fn execute_update(&mut self, sql: &str) -> Result<u64, DatabaseError> {
        tracing::debug!("Executing Oracle update: {}", sql);
        
        // Execute update through JDBC
        let affected = self.jdbc_bridge
            .execute_update(&self.jdbc_conn, sql)
            .map_err(OracleDriver::convert_jdbc_error)?;
        
        Ok(affected)
    }
    
    async fn is_connected(&self) -> bool {
        self.jdbc_conn.is_connected()
    }
    
    async fn close(&self) -> Result<(), DatabaseError> {
        tracing::info!("Closing Oracle connection to {}", self.url);
        // Connection will be closed by Drop implementation
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_oracle_driver_creation() {
        // This test requires lib directory with Oracle JDBC jar
        // For now, just verify compilation
        let driver = OracleDriver::new();
        // Result depends on jar presence
        let _ = driver;
    }
    
    #[test]
    fn test_connection_url_building() {
        let url = OracleDriver::build_connection_url("localhost", 1521, "ORCL");
        assert_eq!(url, "jdbc:oracle:thin:@//localhost:1521/ORCL");
    }
}
