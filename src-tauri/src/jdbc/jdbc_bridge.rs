// JDBC-JNI bridge implementation
// This module provides a bridge to use Java JDBC drivers from Rust

use thiserror::Error;
use std::path::PathBuf;
use std::sync::{Once, Mutex, Arc};
use jni::{JavaVM, InitArgsBuilder, JNIVersion};
use jni::objects::{JString, JObject, JValue, GlobalRef};

/// JDBC error types
#[derive(Error, Debug)]
pub enum JdbcError {
    #[error("JNI error: {0}")]
    Jni(String),
    #[error("JDBC error: {0}")]
    Jdbc(String),
    #[error("Connection error: {0}")]
    Connection(String),
    #[error("Query error: {0}")]
    Query(String),
    #[error("Class not found: {0}")]
    ClassNotFound(String),
    #[error("Method not found: {0}")]
    MethodNotFound(String),
    #[error("Java exception: {0}")]
    JavaException(String),
    #[error("JVM not initialized")]
    JvmNotInitialized,
    #[error("Java 环境未配置，请安装 Java 8+ 并设置 JAVA_HOME 环境变量")]
    JavaEnvironmentNotConfigured,
    #[error("JDBC 驱动文件缺失，请检查 lib 目录是否包含所需的 .jar 文件")]
    JdbcDriverMissing,
}

impl From<jni::errors::Error> for JdbcError {
    fn from(e: jni::errors::Error) -> Self {
        JdbcError::Jni(e.to_string())
    }
}

// Global JVM instance (singleton) wrapped in Option and protected by Mutex
static JVM_STATE: Mutex<Option<Arc<JavaVM>>> = Mutex::new(None);
static INIT: Once = Once::new();

/// Initialize JVM singleton
fn init_jvm(lib_path: &PathBuf) -> Result<Arc<JavaVM>, JdbcError> {
    // Check if already initialized
    {
        let state = JVM_STATE.lock().map_err(|_| JdbcError::JvmNotInitialized)?;
        if let Some(jvm) = state.as_ref() {
            return Ok(Arc::clone(jvm));
        }
    }
    
    let mut init_error: Option<JdbcError> = None;
    
    INIT.call_once(|| {
        // Check JAVA_HOME environment variable
        if std::env::var("JAVA_HOME").is_err() {
            tracing::error!("JAVA_HOME environment variable not set");
            init_error = Some(JdbcError::JavaEnvironmentNotConfigured);
            return;
        }
        
        // Check if lib directory exists
        if !lib_path.exists() {
            tracing::error!("Lib directory does not exist: {:?}", lib_path);
            init_error = Some(JdbcError::JdbcDriverMissing);
            return;
        }
        
        // Build classpath
        let classpath = build_classpath(lib_path);
        
        // Check if classpath is empty (no jar files found)
        if classpath.is_empty() {
            tracing::error!("No JDBC jar files found in lib directory");
            init_error = Some(JdbcError::JdbcDriverMissing);
            return;
        }
        
        tracing::info!("Initializing JVM with classpath: {}", classpath);
        
        // Build JVM arguments with proper escaping for Windows
        let classpath_option = format!("-Djava.class.path={}", classpath);
        tracing::debug!("JVM option: {}", classpath_option);
        
        // Build JVM arguments
        match InitArgsBuilder::new()
            .version(JNIVersion::V8)
            .option(&classpath_option)
            .option("-Xms256m")
            .option("-Xmx512m")
            .build()
        {
            Ok(args) => {
                match JavaVM::new(args) {
                    Ok(jvm) => {
                        if let Ok(mut state) = JVM_STATE.lock() {
                            *state = Some(Arc::new(jvm));
                        }
                    }
                    Err(e) => {
                        tracing::error!("Failed to create JVM: {}", e);
                        init_error = Some(JdbcError::Jni(e.to_string()));
                    }
                }
            }
            Err(e) => {
                tracing::error!("Failed to build JVM args: {}", e);
                init_error = Some(JdbcError::Jni(e.to_string()));
            }
        }
    });
    
    // Return error if initialization failed
    if let Some(e) = init_error {
        return Err(e);
    }
    
    // Get JVM from state
    let state = JVM_STATE.lock().map_err(|_| JdbcError::JvmNotInitialized)?;
    state.as_ref()
        .map(Arc::clone)
        .ok_or(JdbcError::JvmNotInitialized)
}

/// Get JVM instance
fn get_jvm() -> Result<Arc<JavaVM>, JdbcError> {
    let state = JVM_STATE.lock().map_err(|_| JdbcError::JvmNotInitialized)?;
    state.as_ref()
        .map(Arc::clone)
        .ok_or(JdbcError::JvmNotInitialized)
}

/// Build classpath string from lib directory
fn build_classpath(lib_path: &PathBuf) -> String {
    let mut classpath = String::new();
    
    // Add all jar files in lib directory
    if let Ok(entries) = std::fs::read_dir(lib_path) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map_or(false, |ext| ext == "jar") {
                if !classpath.is_empty() {
                    classpath.push(';');
                }
                // Convert to absolute path and use forward slashes for Java compatibility
                let abs_path = if path.is_absolute() {
                    path
                } else {
                    std::fs::canonicalize(&path).unwrap_or(path)
                };
                // Java prefers forward slashes in classpath
                let path_str = abs_path.to_str().unwrap_or("").replace('\\', "/");
                classpath.push_str(&path_str);
            }
        }
    }
    
    classpath
}

/// Check for Java exception and convert to JdbcError
fn check_exception(env: &mut jni::JNIEnv) -> Result<(), JdbcError> {
    if env.exception_check()? {
        let ex = env.exception_occurred()?;
        env.exception_clear()?;
        
        // Get exception message
        let message = env.call_method(&ex, "getMessage", "()Ljava/lang/String;", &[])?
            .l()
            .ok()
            .and_then(|obj| {
                let jstr = JString::from(obj);
                env.get_string(&jstr).ok()
                    .map(|s| s.into())
            })
            .unwrap_or_else(|| "Unknown Java exception".to_string());
        
        return Err(JdbcError::JavaException(message));
    }
    Ok(())
}

/// JDBC bridge for accessing databases through Java drivers
pub struct JdbcBridge {
    lib_path: PathBuf,
}

impl JdbcBridge {
    /// Create a new JDBC bridge
    /// lib_path: path to the lib directory containing JDBC jar files
    pub fn new(lib_path: PathBuf) -> Self {
        Self { lib_path }
    }
    
    /// Initialize Java VM
    pub fn init(&self) -> Result<(), JdbcError> {
        let _jvm = init_jvm(&self.lib_path)?;
        tracing::info!("JDBC bridge initialized successfully");
        Ok(())
    }
    
    /// Load JDBC driver class
    pub fn load_driver(&self, driver_class: &str) -> Result<(), JdbcError> {
        let jvm = get_jvm()?;
        let mut env = jvm.attach_current_thread()?;
        
        tracing::info!("Loading JDBC driver: {}", driver_class);
        
        // Find Class class
        let class_class = env.find_class("java/lang/Class")?;
        
        // Call Class.forName(driver_class)
        let driver_class_str = env.new_string(driver_class)?;
        let result = env.call_static_method(
            class_class,
            "forName",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            &[JValue::Object(&JObject::from(driver_class_str))],
        )?;
        
        if result.l()?.is_null() {
            return Err(JdbcError::ClassNotFound(driver_class.to_string()));
        }
        
        check_exception(&mut env)?;
        
        tracing::info!("JDBC driver loaded: {}", driver_class);
        Ok(())
    }
    
    /// Create a JDBC connection
    pub fn connect(
        &self,
        driver_class: &str,
        url: &str,
        username: &str,
        password: &str,
    ) -> Result<JdbcConnection, JdbcError> {
        let jvm = get_jvm()?;
        let env = jvm.attach_current_thread()?;
        
        tracing::info!("Connecting to database: {}", url);
        
        // Load driver first
        // Need to drop env and reacquire for load_driver
        drop(env);
        self.load_driver(driver_class)?;
        let mut env = jvm.attach_current_thread()?;
        
        // Find DriverManager class
        let dm_class = env.find_class("java/sql/DriverManager")?;
        
        // Build connection URL with credentials
        let url_str = env.new_string(url)?;
        let username_str = env.new_string(username)?;
        let password_str = env.new_string(password)?;
        
        // Call DriverManager.getConnection(url, username, password)
        let conn = env.call_static_method(
            dm_class,
            "getConnection",
            "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/sql/Connection;",
            &[
                JValue::Object(&JObject::from(url_str)),
                JValue::Object(&JObject::from(username_str)),
                JValue::Object(&JObject::from(password_str)),
            ],
        )?;
        
        let conn_obj = conn.l()?;
        
        if conn_obj.is_null() {
            return Err(JdbcError::Connection("Failed to get connection".to_string()));
        }
        
        check_exception(&mut env)?;
        
        // Create a global reference to the connection object
        let conn_global = env.new_global_ref(&conn_obj)?;
        
        tracing::info!("Connected to database: {}", url);
        
        Ok(JdbcConnection {
            url: url.to_string(),
            driver_class: driver_class.to_string(),
            connected: true,
            conn_obj: Arc::new(Mutex::new(Some(conn_global))),
        })
    }
    
    /// Execute a query
    pub fn execute_query(
        &self,
        conn: &JdbcConnection,
        sql: &str,
    ) -> Result<JdbcResultSet, JdbcError> {
        let jvm = get_jvm()?;
        let mut env = jvm.attach_current_thread()?;
        
        tracing::debug!("Executing query: {}", sql);
        
        let conn_guard = conn.conn_obj.lock().map_err(|_| JdbcError::Connection("Connection lock error".to_string()))?;
        let conn_obj = conn_guard.as_ref().ok_or_else(|| JdbcError::Connection("Connection closed".to_string()))?;
        
        // Create Statement
        let stmt = env.call_method(
            conn_obj.as_obj(),
            "createStatement",
            "()Ljava/sql/Statement;",
            &[],
        )?;
        let stmt_obj = stmt.l()?;
        
        if stmt_obj.is_null() {
            return Err(JdbcError::Query("Failed to create statement".to_string()));
        }
        
        // Execute query
        let sql_str = env.new_string(sql)?;
        let rs = env.call_method(
            &stmt_obj,
            "executeQuery",
            "(Ljava/lang/String;)Ljava/sql/ResultSet;",
            &[JValue::Object(&JObject::from(sql_str))],
        )?;
        let rs_obj = rs.l()?;
        
        if rs_obj.is_null() {
            return Err(JdbcError::Query("Query returned null result set".to_string()));
        }
        
        check_exception(&mut env)?;
        
        // Get ResultSetMetaData
        let meta = env.call_method(&rs_obj, "getMetaData", "()Ljava/sql/ResultSetMetaData;", &[])?;
        let meta_obj = meta.l()?;
        
        // Get column count
        let col_count = env.call_method(&meta_obj, "getColumnCount", "()I", &[])?
            .i()? as usize;
        
        // Get column names
        let mut columns = Vec::with_capacity(col_count);
        for i in 1..=col_count {
            let col_name = env.call_method(
                &meta_obj,
                "getColumnName",
                "(I)Ljava/lang/String;",
                &[JValue::Int(i as i32)],
            )?;
            let col_name_obj = col_name.l()?;
            let col_jstr = JString::from(col_name_obj);
            let col_str = env.get_string(&col_jstr)?;
            columns.push(col_str.into());
        }
        
        // Iterate through rows
        let mut rows = Vec::new();
        while env.call_method(&rs_obj, "next", "()Z", &[])?.z()? {
            let mut row = Vec::with_capacity(col_count);
            for i in 1..=col_count {
                let value = env.call_method(
                    &rs_obj,
                    "getString",
                    "(I)Ljava/lang/String;",
                    &[JValue::Int(i as i32)],
                )?;
                let value_obj = value.l()?;
                if value_obj.is_null() {
                    row.push("NULL".to_string());
                } else {
                    let value_jstr = JString::from(value_obj);
                    let value_str = env.get_string(&value_jstr)?;
                    row.push(value_str.into());
                }
            }
            rows.push(row);
        }
        
        check_exception(&mut env)?;
        
        tracing::info!("Query executed, {} rows returned", rows.len());
        
        Ok(JdbcResultSet {
            columns,
            rows,
        })
    }

    /// Execute an update/insert/delete
    pub fn execute_update(
        &self,
        conn: &JdbcConnection,
        sql: &str,
    ) -> Result<u64, JdbcError> {
        let jvm = get_jvm()?;
        let mut env = jvm.attach_current_thread()?;
        
        tracing::debug!("Executing update: {}", sql);
        
        let conn_guard = conn.conn_obj.lock().map_err(|_| JdbcError::Connection("Connection lock error".to_string()))?;
        let conn_obj = conn_guard.as_ref().ok_or_else(|| JdbcError::Connection("Connection closed".to_string()))?;
        
        // Create Statement
        let stmt = env.call_method(
            conn_obj.as_obj(),
            "createStatement",
            "()Ljava/sql/Statement;",
            &[],
        )?;
        let stmt_obj = stmt.l()?;
        
        // Execute update
        let sql_str = env.new_string(sql)?;
        let affected = env.call_method(
            &stmt_obj,
            "executeUpdate",
            "(Ljava/lang/String;)I",
            &[JValue::Object(&JObject::from(sql_str))],
        )?
        .i()? as u64;
        
        check_exception(&mut env)?;
        
        tracing::info!("Update executed, {} rows affected", affected);
        
        Ok(affected)
    }
}

/// JDBC connection
pub struct JdbcConnection {
    url: String,
    driver_class: String,
    connected: bool,
    conn_obj: Arc<Mutex<Option<GlobalRef>>>,
}

impl JdbcConnection {
    pub fn is_connected(&self) -> bool {
        self.connected
    }

    pub fn get_url(&self) -> &str {
        &self.url
    }

    pub fn get_driver_class(&self) -> &str {
        &self.driver_class
    }

    /// Close the JDBC connection
    pub fn close(&mut self) {
        if let Ok(mut guard) = self.conn_obj.lock() {
            if let Some(conn_obj) = guard.take() {
                if let Ok(jvm) = get_jvm() {
                    if let Ok(mut env) = jvm.attach_current_thread() {
                        let _ = env.call_method(conn_obj.as_obj(), "close", "()V", &[]);
                    }
                }
            }
        }
        self.connected = false;
        tracing::info!("JDBC connection closed for: {}", self.url);
    }
}

impl Drop for JdbcConnection {
    fn drop(&mut self) {
        self.close();
    }
}

/// JDBC result set
#[derive(Debug)]
pub struct JdbcResultSet {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_jdbc_bridge_creation() {
        let bridge = JdbcBridge::new(PathBuf::from("./lib"));
        // Init may fail if no JVM is installed, which is expected in test environment
        let _ = bridge.init();
    }
    
    #[test]
    fn test_classpath_building() {
        let bridge = JdbcBridge::new(PathBuf::from("./lib"));
        let classpath = build_classpath(&bridge.lib_path);
        // Just verify it doesn't crash
        println!("Classpath: {}", classpath);
    }
}
