// MySQL database driver implementation
// Uses mysql_async crate for async MySQL connections

use async_trait::async_trait;
use mysql_async::{prelude::*, Conn, Opts, Row, consts::ColumnType};
use crate::database::{DatabaseDriver, Connection, DatabaseConfig, QueryResult};
use crate::errors::DatabaseError;

/// MySQL driver implementation
pub struct MySQLDriver;

impl MySQLDriver {
    /// Create a new MySQL driver
    pub fn new() -> Self {
        Self
    }
    
    /// Build connection options from config
    fn build_opts(
        host: &str,
        port: u16,
        database: &str,
        username: &str,
        password: &str,
    ) -> Result<Opts, DatabaseError> {
        Opts::from_url(format!(
            "mysql://{}:{}@{}:{}/{}",
            username, password, host, port, database
        ).as_str())
        .map_err(|e| DatabaseError::InvalidConfig(e.to_string()))
    }
    
    /// Convert MySQL row to JSON value
    fn row_to_json(row: &Row) -> Result<serde_json::Value, DatabaseError> {
        let mut map = serde_json::Map::new();

        // Get columns as a slice
        let columns = row.columns_ref();

        for (idx, column) in columns.iter().enumerate() {
            let name = column.name_str().to_string();
            
            // Use get_opt to safely handle NULL values
            let value: serde_json::Value = match column.column_type() {
                ColumnType::MYSQL_TYPE_LONG |
                ColumnType::MYSQL_TYPE_INT24 |
                ColumnType::MYSQL_TYPE_SHORT |
                ColumnType::MYSQL_TYPE_TINY => {
                    match row.get_opt::<i64, _>(idx) {
                        Some(Ok(v)) => serde_json::json!(v),
                        Some(Err(_)) => serde_json::Value::Null,
                        None => serde_json::Value::Null,
                    }
                }
                ColumnType::MYSQL_TYPE_DOUBLE |
                ColumnType::MYSQL_TYPE_FLOAT => {
                    match row.get_opt::<f64, _>(idx) {
                        Some(Ok(v)) => serde_json::json!(v),
                        Some(Err(_)) => serde_json::Value::Null,
                        None => serde_json::Value::Null,
                    }
                }
                _ => {
                    // For string types, handle NULL properly
                    match row.get_opt::<Option<String>, _>(idx) {
                        Some(Ok(Some(v))) => serde_json::json!(v),
                        Some(Ok(None)) => serde_json::Value::Null,
                        Some(Err(_)) => {
                            // Try as bytes if string conversion fails
                            match row.get_opt::<Option<Vec<u8>>, _>(idx) {
                                Some(Ok(Some(v))) => {
                                    String::from_utf8(v)
                                        .map(|s| serde_json::json!(s))
                                        .unwrap_or(serde_json::Value::Null)
                                }
                                _ => serde_json::Value::Null,
                            }
                        }
                        None => serde_json::Value::Null,
                    }
                }
            };

            map.insert(name, value);
        }

        Ok(serde_json::Value::Object(map))
    }
}

#[async_trait]
impl DatabaseDriver for MySQLDriver {
    async fn connect(&self, config: &DatabaseConfig) -> Result<Box<dyn Connection>, DatabaseError> {
        if let DatabaseConfig::MySQL {
            host,
            port,
            database,
            username,
            password,
        } = config
        {
            let opts = Self::build_opts(host, *port, database, username, password)?;
            
            let conn = Conn::new(opts)
                .await
                .map_err(|e| DatabaseError::ConnectionError(e.to_string()))?;
            
            Ok(Box::new(MySQLConnection { _conn: conn }))
        } else {
            Err(DatabaseError::InvalidConfig("Expected MySQL configuration".to_string()))
        }
    }
    
    async fn test_connection(&self, config: &DatabaseConfig) -> Result<String, DatabaseError> {
        let mut conn = self.connect(config).await?;
        
        // Execute a simple query to test connection
        let _result = conn.execute_query("SELECT 1").await?;
        
        Ok("MySQL connection successful".to_string())
    }
    
    fn driver_name(&self) -> &str {
        "MySQL Driver"
    }
}

/// MySQL connection wrapper
pub struct MySQLConnection {
    _conn: Conn,
}

#[async_trait]
impl Connection for MySQLConnection {
    async fn execute_query(&mut self, sql: &str) -> Result<QueryResult, DatabaseError> {
        tracing::debug!("Executing MySQL query: {}", sql);

        // Execute query
        let rows: Vec<Row> = self._conn.query(sql).await
            .map_err(|e| DatabaseError::QueryError(e.to_string()))?;

        // Get column names from first row if available
        let columns = if !rows.is_empty() {
            rows[0].columns_ref()
                .iter()
                .map(|c| c.name_str().to_string())
                .collect()
        } else {
            vec![]
        };

        // Convert rows to JSON
        let json_rows: Result<Vec<serde_json::Value>, _> = rows
            .iter()
            .map(|row| MySQLDriver::row_to_json(row))
            .collect();

        let json_rows = json_rows.map_err(|e| DatabaseError::QueryError(e.to_string()))?;
        let row_count = json_rows.len();

        // Convert Vec<Value> to Vec<Vec<Value>>
        let rows = json_rows.into_iter().map(|row| {
            if let serde_json::Value::Object(obj) = row {
                obj.into_values().collect()
            } else {
                vec![]
            }
        }).collect();

        Ok(QueryResult {
            columns,
            rows,
            row_count,
        })
    }
    
    async fn execute_update(&mut self, sql: &str) -> Result<u64, DatabaseError> {
        tracing::debug!("Executing MySQL update: {}", sql);

        // Execute update statement
        self._conn.query_drop(sql).await
            .map_err(|e| DatabaseError::QueryError(e.to_string()))?;

        // For now, return 0 as query_drop doesn't provide affected_rows
        // In a full implementation, you'd use conn.exec_iter() or conn.query()
        Ok(0)
    }

    async fn is_connected(&self) -> bool {
        true // Placeholder - check connection status
    }
    
    async fn close(&self) -> Result<(), DatabaseError> {
        tracing::info!("Closing MySQL connection");
        // mysql_async handles connection cleanup automatically
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_mysql_driver_creation() {
        let driver = MySQLDriver::new();
        assert_eq!(driver.driver_name(), "MySQL Driver");
    }
}
