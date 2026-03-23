// Logging management commands

use tauri::State;
use crate::logging::Logger;

/// Get recent log entries
#[tauri::command]
pub async fn get_logs(
    limit: usize,
    logger: State<'_, Logger>,
) -> Result<Vec<crate::logging::LogEntry>, String> {
    // Read all log files and parse entries
    let mut all_entries = Vec::new();

    // Get log files sorted by name (most recent last)
    if let Ok(files) = logger.get_log_files() {
        // Read files in reverse order (most recent first)
        for filename in files.into_iter().rev() {
            if let Ok(content) = logger.read_log_file(&filename) {
                // Parse log entries
                for line in content.lines() {
                    if let Some(entry) = parse_log_line(line) {
                        all_entries.push(entry);
                    }
                }
            }
            if all_entries.len() >= limit {
                break;
            }
        }
    }

    // Take only the requested limit
    all_entries.truncate(limit);
    Ok(all_entries)
}

/// Clear all log files
#[tauri::command]
pub async fn clear_logs(
    logger: State<'_, Logger>,
) -> Result<usize, String> {
    logger.clear_logs()
        .map(|files| files.len())
        .map_err(|e| e.to_string())
}

/// Get list of available log files
#[tauri::command]
pub async fn get_log_files(
    logger: State<'_, Logger>,
) -> Result<Vec<String>, String> {
    logger.get_log_files()
        .map_err(|e| e.to_string())
}

/// Parse a log line into a LogEntry
/// Expected format: TIMESTAMP LEVEL TARGET: MESSAGE
fn parse_log_line(line: &str) -> Option<crate::logging::LogEntry> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }

    // Parse format like: 2025-03-20T10:15:30.123456Z INFO my_module::my_function: Message here
    let parts: Vec<&str> = trimmed.splitn(4, ' ').collect();
    if parts.len() < 4 {
        return None;
    }

    let timestamp = parts[0].to_string();
    let level = parts[1].to_string();

    // Extract module from target (e.g., "my_module::my_function" -> "my_module")
    let target = parts[2].trim_end_matches(':');
    let module = target.split("::").next().map(|s| s.to_string());

    // The rest is the message
    let message = parts[3..].join(" ");

    Some(crate::logging::LogEntry {
        timestamp,
        level,
        message,
        module,
    })
}
