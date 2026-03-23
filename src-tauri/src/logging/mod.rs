// Logging module using tracing framework
// Provides file-based logging with rotation and cleanup

pub mod logger;

pub use logger::{Logger, LogEntry};
