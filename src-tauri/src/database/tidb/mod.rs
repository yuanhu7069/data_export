// TiDB database driver implementation
// TiDB is compatible with MySQL protocol, so we reuse MySQL driver

use async_trait::async_trait;
use std::sync::Arc;
use crate::database::{DatabaseDriver, Connection, DatabaseConfig, QueryResult};
use crate::errors::DatabaseError;
use crate::database::mysql::MySQLDriver;

/// TiDB driver implementation (wraps MySQL driver)
pub struct TiDBDriver {
    mysql_driver: Arc<MySQLDriver>,
}

impl TiDBDriver {
    /// Create a new TiDB driver
    pub fn new() -> Self {
        Self {
            mysql_driver: Arc::new(MySQLDriver::new()),
        }
    }
}

#[async_trait]
impl DatabaseDriver for TiDBDriver {
    async fn connect(&self, config: &DatabaseConfig) -> Result<Box<dyn Connection>, DatabaseError> {
        if let DatabaseConfig::TiDB {
            host,
            port,
            database,
            username,
            password,
        } = config
        {
            // Convert TiDB config to MySQL config
            let mysql_config = DatabaseConfig::MySQL {
                host: host.clone(),
                port: *port,
                database: database.clone(),
                username: username.clone(),
                password: password.clone(),
            };
            
            let conn = self.mysql_driver.connect(&mysql_config).await?;
            
            Ok(Box::new(TiDBConnection::new(conn)))
        } else {
            Err(DatabaseError::InvalidConfig("Expected TiDB configuration".to_string()))
        }
    }
    
    async fn test_connection(&self, config: &DatabaseConfig) -> Result<String, DatabaseError> {
        let mut conn = self.connect(config).await?;
        
        // Execute a simple query to test connection
        let _result = conn.execute_query("SELECT 1").await?;
        
        Ok("TiDB connection successful".to_string())
    }
    
    fn driver_name(&self) -> &str {
        "TiDB Driver"
    }
}

/// TiDB connection wrapper (delegates to MySQL connection)
pub struct TiDBConnection {
    mysql_conn: Box<dyn Connection>,
}

impl TiDBConnection {
    pub fn new(mysql_conn: Box<dyn Connection>) -> Self {
        Self { mysql_conn }
    }
}

#[async_trait]
impl Connection for TiDBConnection {
    async fn execute_query(&mut self, sql: &str) -> Result<QueryResult, DatabaseError> {
        self.mysql_conn.execute_query(sql).await
    }
    
    async fn execute_update(&mut self, sql: &str) -> Result<u64, DatabaseError> {
        self.mysql_conn.execute_update(sql).await
    }
    
    async fn is_connected(&self) -> bool {
        self.mysql_conn.is_connected().await
    }
    
    async fn close(&self) -> Result<(), DatabaseError> {
        tracing::info!("Closing TiDB connection");
        self.mysql_conn.close().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_tidb_driver_creation() {
        let driver = TiDBDriver::new();
        assert_eq!(driver.driver_name(), "TiDB Driver");
    }
}
