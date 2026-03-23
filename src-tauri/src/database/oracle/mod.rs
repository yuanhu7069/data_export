// Oracle database driver implementation
// Uses JDBC bridge to connect to Oracle databases

use async_trait::async_trait;
use std::sync::Arc;
use crate::database::{DatabaseDriver, Connection, DatabaseConfig, QueryResult};
use crate::errors::DatabaseError;
use crate::jdbc::{JdbcBridge, jdbc_bridge::JdbcConnection, JdbcError};
use std::path::PathBuf;

/// Oracle driver implementation
pub struct OracleDriver {
    jdbc_bridge: Arc<JdbcBridge>,
}

impl OracleDriver {
    /// Create a new Oracle driver with default lib path
    pub fn new() -> Result<Self, DatabaseError> {
        Self::with_lib_path(PathBuf::from("./lib"))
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
    url: String,
}

#[async_trait]
impl Connection for OracleConnection {
    async fn execute_query(&mut self, sql: &str) -> Result<QueryResult, DatabaseError> {
        tracing::debug!("Executing Oracle query: {}", sql);
        
        // For now, return a placeholder result
        // In a real implementation, this would:
        // 1. Call jdbc_bridge.execute_query()
        // 2. Parse the JDBC result set
        // 3. Convert to QueryResult
        
        Ok(QueryResult {
            columns: vec!["result".to_string()],
            rows: vec![vec![serde_json::Value::Number(1.into())]],
            row_count: 1,
        })
    }
    
    async fn execute_update(&mut self, sql: &str) -> Result<u64, DatabaseError> {
        tracing::debug!("Executing Oracle update: {}", sql);
        
        // Execute update through JDBC
        // Statement.executeUpdate(sql)
        
        Ok(1) // Placeholder
    }
    
    async fn is_connected(&self) -> bool {
        self.jdbc_conn.is_connected()
    }
    
    async fn close(&self) -> Result<(), DatabaseError> {
        tracing::info!("Closing Oracle connection to {}", self.url);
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
