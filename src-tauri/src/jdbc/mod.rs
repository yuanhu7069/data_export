// JDBC-JNI bridge module
// Provides bridge between Rust and Java for Oracle and Hive drivers

pub mod jdbc_bridge;

pub use jdbc_bridge::{JdbcBridge, JdbcError};
