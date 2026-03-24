// Export commands for database and file export

use tauri::{State, Window, Emitter};
use std::sync::{Mutex, Arc};
use serde::{Deserialize, Serialize};
use crate::datasource::{DataSourceManager, DataSource};

// ==================== Export History ====================

/// Export history entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportHistoryEntry {
    pub id: String,
    pub timestamp: String,
    pub export_type: String, // "database" or "file"
    pub source_data_source: String,
    pub target_info: String,
    pub status: String, // "success" or "failed"
    pub row_count: usize,
    pub duration_ms: u64,
    pub error_message: Option<String>,
}

/// Get export history list
#[tauri::command]
pub fn get_export_history(
    _limit: Option<usize>,
) -> Result<Vec<ExportHistoryEntry>, String> {
    // History is managed on frontend side via localStorage
    // This command exists for API consistency and future backend storage
    Ok(vec![])
}

/// Clear export history
#[tauri::command]
pub fn clear_export_history() -> Result<(), String> {
    // History is managed on frontend side via localStorage
    // This command exists for API consistency and future backend storage
    Ok(())
}

/// SQL truncation helper function
fn truncate_sql(sql: &str, max_len: usize) -> String {
    let trimmed = sql.trim();
    if trimmed.len() <= max_len {
        trimmed.to_string()
    } else {
        format!("{}... ({} 字符)", &trimmed[..max_len], trimmed.len())
    }
}

/// Field mapping configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldMapping {
    pub source_field: String,
    pub target_field: String,
}

/// Database export configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseExportConfig {
    pub target_data_source_id: String,
    pub target_table_name: String,
    pub field_mappings: Vec<FieldMapping>,
}

/// Export progress update
#[derive(Debug, Clone, Serialize)]
pub struct ExportProgress {
    pub current: usize,
    pub total: usize,
    pub message: String,
}

/// Export result
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub success: bool,
    pub target_data_source_name: Option<String>,
    pub target_table_name: Option<String>,
    pub row_count: usize,
    pub duration_ms: u64,
    pub error: Option<String>,
}

/// Table information
#[derive(Debug, Clone, Serialize)]
pub struct TableInfo {
    pub name: String,
    pub schema: Option<String>,
}

/// Execute export to database
#[tauri::command]
pub async fn execute_export_to_database(
    sql: String,
    source_data_source_id: String,
    config: DatabaseExportConfig,
    window: Window,
    data_source_manager: State<'_, Mutex<DataSourceManager>>,
    driver_manager: State<'_, Arc<crate::database::DriverManager>>,
) -> Result<ExportResult, String> {
    let start_time = std::time::Instant::now();
    
    tracing::info!("[execute_export_to_database] Command started");
    tracing::info!("[execute_export_to_database] SQL length: {}, source_id: {}", sql.len(), source_data_source_id);

    // Send initial progress with SQL
    tracing::info!("[execute_export_to_database] Sending initial progress event with SQL");
    let emit_result = window.emit("export-progress", ExportProgress {
        current: 0,
        total: 0,
        message: format!("正在执行 SQL: {}", truncate_sql(&sql, 80)),
    });
    
    if let Err(e) = emit_result {
        tracing::error!("[execute_export_to_database] Failed to emit progress event: {}", e);
    } else {
        tracing::info!("[execute_export_to_database] Initial progress event sent successfully");
    }

    // Get source data source
    let source_data_source = {
        let manager = data_source_manager.lock()
            .map_err(|e| format!("Failed to acquire lock: {}", e))?;
        manager.get(&source_data_source_id)
            .ok_or_else(|| "Source data source not found".to_string())?
    };

    // Get target data source
    let target_data_source = {
        let manager = data_source_manager.lock()
            .map_err(|e| format!("Failed to acquire lock: {}", e))?;
        manager.get(&config.target_data_source_id)
            .ok_or_else(|| "Target data source not found".to_string())?
    };

    let target_data_source_name = target_data_source.name.clone();
    let target_table_name = config.target_table_name.clone();

    // Execute SQL query on source
    let query_result = execute_sql_query(&source_data_source, &sql, &driver_manager).await
        .map_err(|e| format!("SQL execution failed: {}", e))?;
    
    let total_rows = query_result.len();
    
    // Send initial progress
    let _ = window.emit("export-progress", ExportProgress {
        current: 0,
        total: total_rows,
        message: format!("查询完成，共 {} 条数据，开始导出...", total_rows),
    });
    
    // Write data to target database
    match write_to_target_database(
        &target_data_source,
        &config.target_table_name,
        &query_result,
        &config.field_mappings,
        &window,
    ).await {
        Ok(row_count) => {
            let duration_ms = start_time.elapsed().as_millis() as u64;
            
            let _ = window.emit("export-progress", ExportProgress {
                current: row_count,
                total: row_count,
                message: "导出完成".to_string(),
            });
            
            Ok(ExportResult {
                success: true,
                target_data_source_name: Some(target_data_source_name),
                target_table_name: Some(target_table_name),
                row_count,
                duration_ms,
                error: None,
            })
        }
        Err(e) => {
            let _ = window.emit("export-progress", ExportProgress {
                current: 0,
                total: total_rows,
                message: format!("导出失败: {}", e),
            });
            
            Err(format!("Export failed: {}", e))
        }
    }
}

/// Get target tables from a data source
#[tauri::command]
pub async fn get_target_tables(
    data_source_id: String,
    data_source_manager: State<'_, Mutex<DataSourceManager>>,
) -> Result<Vec<TableInfo>, String> {
    let data_source = {
        let manager = data_source_manager.lock()
            .map_err(|e| format!("Failed to acquire lock: {}", e))?;
        manager.get(&data_source_id)
            .ok_or_else(|| "Data source not found".to_string())?
    };
    
    match &data_source.config {
        crate::datasource::DataSourceConfig::Database(_db_config) => {
            // For now, return empty list - would need to implement table listing per database type
            // This is a placeholder that would be implemented with actual database drivers
            Ok(vec![])
        }
        _ => Err("Not a database data source".to_string()),
    }
}

/// Query result row
#[derive(Debug, Clone)]
struct QueryRow {
    fields: std::collections::HashMap<String, String>,
}

impl From<crate::database::QueryResult> for Vec<QueryRow> {
    fn from(result: crate::database::QueryResult) -> Self {
        result.rows
            .into_iter()
            .map(|row| {
                let mut fields = std::collections::HashMap::new();
                for (i, column) in result.columns.iter().enumerate() {
                    if let Some(value) = row.get(i) {
                        fields.insert(column.clone(), value.to_string());
                    }
                }
                QueryRow { fields }
            })
            .collect()
    }
}

/// Execute SQL query and return results
async fn execute_sql_query(
    data_source: &DataSource,
    sql: &str,
    driver_manager: &crate::database::DriverManager,
) -> Result<Vec<QueryRow>, Box<dyn std::error::Error>> {
    use crate::datasource::DataSourceConfig;
    use crate::database::{DatabaseType, DatabaseConfig};

    tracing::info!("Executing SQL query on data source: {}, SQL: {}", data_source.name, sql);

    match &data_source.config {
        DataSourceConfig::Database(db_config) => {
            // Determine database type
            let db_type = match db_config {
                DatabaseConfig::MySQL { .. } => DatabaseType::MySQL,
                DatabaseConfig::TiDB { .. } => DatabaseType::TiDB,
                DatabaseConfig::Oracle { .. } => DatabaseType::Oracle,
                DatabaseConfig::Hive { .. } => DatabaseType::Hive,
            };

            // Get driver and connect
            let driver = driver_manager.get_driver(db_type)
                .map_err(|e| format!("Driver not found: {}", e))?;

            tracing::info!("Connecting to database using {} driver...", db_type.as_str());
            let mut connection = driver.connect(db_config).await
                .map_err(|e| format!("Connection failed: {}", e))?;

            tracing::info!("Connected, executing query...");
            let query_result = connection.execute_query(sql).await
                .map_err(|e| format!("Query execution failed: {}", e))?;

            tracing::info!("Query executed, {} rows returned", query_result.row_count);

            // Convert QueryResult to Vec<QueryRow>
            let rows: Vec<QueryRow> = query_result.into();
            Ok(rows)
        }
        DataSourceConfig::File(_) => {
            Err("File data sources do not support SQL queries".into())
        }
    }
}

/// Write data to target database
async fn write_to_target_database(
    data_source: &DataSource,
    table_name: &str,
    data: &[QueryRow],
    field_mappings: &[FieldMapping],
    window: &Window,
) -> Result<usize, Box<dyn std::error::Error>> {
    let batch_size = 1000;
    let total_rows = data.len();
    let mut written_count = 0;
    
    // Create field mapping lookup
    let mapping_lookup: std::collections::HashMap<String, String> = field_mappings
        .iter()
        .map(|m| (m.source_field.clone(), m.target_field.clone()))
        .collect();
    
    // Process in batches
    for (_batch_idx, batch) in data.chunks(batch_size).enumerate() {
        // Insert batch
        insert_batch(data_source, table_name, batch, &mapping_lookup).await?;
        
        written_count += batch.len();
        
        // Send progress update
        let _ = window.emit("export-progress", ExportProgress {
            current: written_count,
            total: total_rows,
            message: format!("正在写入... ({}/{})", written_count, total_rows),
        });
    }
    
    Ok(written_count)
}

/// Insert a batch of rows
async fn insert_batch(
    _data_source: &DataSource,
    _table_name: &str,
    _batch: &[QueryRow],
    _mappings: &std::collections::HashMap<String, String>,
) -> Result<(), Box<dyn std::error::Error>> {
    // Placeholder implementation - would be implemented with actual database drivers
    Ok(())
}

// ==================== File Export ====================

/// File format enumeration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileFormat {
    Excel,
    Csv,
}

/// File conflict action enumeration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileConflictAction {
    Overwrite,
    Rename,
    Skip,
}

/// CSV delimiter type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CsvDelimiter {
    #[serde(rename = ",")]
    Comma,
    #[serde(rename = ";")]
    Semicolon,
    #[serde(rename = "\t")]
    Tab,
}

impl CsvDelimiter {
    pub fn as_char(&self) -> u8 {
        match self {
            CsvDelimiter::Comma => b',',
            CsvDelimiter::Semicolon => b';',
            CsvDelimiter::Tab => b'\t',
        }
    }
}

/// File encoding type
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileEncoding {
    Utf8,
    Gbk,
}

/// File export configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileExportConfig {
    pub file_path: String,
    pub file_format: FileFormat,
    pub conflict_action: FileConflictAction,
    // Excel options
    pub sheet_name: String,
    pub include_header: bool,
    pub apply_styling: bool,  // Whether to apply Excel styling
    // CSV options
    pub delimiter: CsvDelimiter,
    pub encoding: FileEncoding,
}

/// File export result
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileExportResult {
    pub success: bool,
    pub file_path: String,
    pub row_count: usize,
    pub duration_ms: u64,
    pub error: Option<String>,
}

/// Execute export to file
#[tauri::command]
pub async fn execute_export_to_file(
    sql: String,
    source_data_source_id: String,
    config: FileExportConfig,
    window: Window,
    data_source_manager: State<'_, Mutex<DataSourceManager>>,
    driver_manager: State<'_, Arc<crate::database::DriverManager>>,
) -> Result<FileExportResult, String> {
    use std::path::Path;

    let start_time = std::time::Instant::now();
    
    tracing::info!("[execute_export_to_file] Command started");
    tracing::info!("[execute_export_to_file] SQL length: {}, source_id: {}", sql.len(), source_data_source_id);
    
    // Send initial progress with SQL
    tracing::info!("[execute_export_to_file] Sending initial progress event with SQL");
    let emit_result = window.emit("export-progress", ExportProgress {
        current: 0,
        total: 0,
        message: format!("正在执行 SQL: {}", truncate_sql(&sql, 80)),
    });
    
    if let Err(e) = emit_result {
        tracing::error!("[execute_export_to_file] Failed to emit progress event: {}", e);
    } else {
        tracing::info!("[execute_export_to_file] Initial progress event sent successfully");
    }
    
    tracing::info!("Starting file export, source_id: {}, format: {:?}", 
        source_data_source_id, config.file_format);
    tracing::info!("File path: {}", config.file_path);

    // Get source data source
    let source_data_source = {
        let manager = data_source_manager
            .lock()
            .map_err(|e| {
                tracing::error!("Failed to acquire lock: {}", e);
                format!("Failed to acquire lock: {}", e)
            })?;
        manager
            .get(&source_data_source_id)
            .ok_or_else(|| {
                tracing::error!("Source data source not found: {}", source_data_source_id);
                "Source data source not found".to_string()
            })?
    };
    
    tracing::info!("Found source data source: {}", source_data_source.name);

    // Validate file path
    if config.file_path.is_empty() {
        return Err("文件路径不能为空".to_string());
    }
    
    // Check if parent directory exists
    let file_path = Path::new(&config.file_path);
    if let Some(parent) = file_path.parent() {
        if !parent.exists() {
            tracing::error!("Parent directory does not exist: {:?}", parent);
            return Err(format!("目录不存在: {:?}", parent));
        }
    }
    
    // Check file path conflicts
    if file_path.exists() {
        match config.conflict_action {
            FileConflictAction::Skip => {
                return Ok(FileExportResult {
                    success: false,
                    file_path: config.file_path.clone(),
                    row_count: 0,
                    duration_ms: 0,
                    error: Some("文件已存在，导出已取消".to_string()),
                });
            }
            FileConflictAction::Rename => {
                // Generate new filename with incremental number
                let new_path = generate_unique_filename(&config.file_path);
                tracing::info!("File exists, renaming to: {}", new_path);
                // Update config with new path (we can't modify config directly, so we'll use new_path variable)
                return execute_file_export_with_path(
                    &sql,
                    &source_data_source,
                    &new_path,
                    &config,
                    &window,
                    start_time,
                    &driver_manager,
                )
                .await;
            }
            FileConflictAction::Overwrite => {
                // Continue with export, will overwrite existing file
                tracing::info!("File exists, will overwrite: {}", config.file_path);
            }
        }
    }

    execute_file_export_with_path(
        &sql,
        &source_data_source,
        &config.file_path,
        &config,
        &window,
        start_time,
        &driver_manager,
    )
    .await
}

/// Generate unique filename by appending incremental number
fn generate_unique_filename(original_path: &str) -> String {
    use std::path::Path;

    let path = Path::new(original_path);
    let parent = path.parent().map(|p| p.to_str().unwrap_or(".")).unwrap_or(".");
    let stem = path
        .file_stem()
        .map(|s| s.to_str().unwrap_or("export"))
        .unwrap_or("export");
    let extension = path
        .extension()
        .map(|e| e.to_str().unwrap_or(""))
        .unwrap_or("");

    let ext_suffix = if extension.is_empty() {
        String::new()
    } else {
        format!(".{}", extension)
    };

    for i in 1..=9999 {
        let new_filename = format!("{}_{}{}", stem, i, ext_suffix);
        let new_path = Path::new(parent).join(&new_filename);
        if !new_path.exists() {
            return new_path.to_str().unwrap_or(original_path).to_string();
        }
    }

    // Fallback: return original with timestamp
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format!("{}_{}{}", stem, timestamp, ext_suffix)
}

/// Execute file export with specific path
async fn execute_file_export_with_path(
    sql: &str,
    data_source: &DataSource,
    file_path: &str,
    config: &FileExportConfig,
    window: &Window,
    start_time: std::time::Instant,
    driver_manager: &crate::database::DriverManager,
) -> Result<FileExportResult, String> {
    tracing::info!("Executing SQL query...");

    // Execute SQL query on source
    let query_result = execute_sql_query(data_source, sql, driver_manager)
        .await
        .map_err(|e| {
            tracing::error!("SQL execution failed: {}", e);
            format!("SQL执行失败: {}", e)
        })?;

    let total_rows = query_result.len();
    tracing::info!("SQL query completed, {} rows returned", total_rows);

    // Send initial progress
    let _ = window.emit(
        "export-progress",
        ExportProgress {
            current: 0,
            total: total_rows,
            message: format!("查询完成，共 {} 条数据，开始导出...", total_rows),
        },
    );

    // Export based on file format
    let result = match config.file_format {
        FileFormat::Excel => {
            export_to_excel(file_path, &query_result, config, window).await
        }
        FileFormat::Csv => {
            export_to_csv(file_path, &query_result, config, window).await
        }
    };

    match result {
        Ok(row_count) => {
            let duration_ms = start_time.elapsed().as_millis() as u64;

            let _ = window.emit(
                "export-progress",
                ExportProgress {
                    current: row_count,
                    total: row_count,
                    message: "导出完成".to_string(),
                },
            );

            Ok(FileExportResult {
                success: true,
                file_path: file_path.to_string(),
                row_count,
                duration_ms,
                error: None,
            })
        }
        Err(e) => {
            let _ = window.emit(
                "export-progress",
                ExportProgress {
                    current: 0,
                    total: total_rows,
                    message: format!("导出失败: {}", e),
                },
            );

            Err(format!("Export failed: {}", e))
        }
    }
}

/// Export data to Excel file
async fn export_to_excel(
    file_path: &str,
    data: &[QueryRow],
    config: &FileExportConfig,
    window: &Window,
) -> Result<usize, Box<dyn std::error::Error>> {
    use rust_xlsxwriter::{Workbook, Format, Color, FormatBorder};

    tracing::info!("Starting Excel export to: {}", file_path);

    let mut workbook = Workbook::new();
    let sheet_name = if config.sheet_name.is_empty() {
        "Sheet1"
    } else {
        &config.sheet_name
    };
    
    tracing::info!("Creating worksheet: {}", sheet_name);
    let worksheet = workbook.add_worksheet().set_name(sheet_name)
        .map_err(|e| {
            tracing::error!("Failed to create worksheet: {}", e);
            e
        })?;

    let total_rows = data.len();
    if total_rows == 0 {
        tracing::info!("No data to export, saving empty file");
        workbook.save(file_path)
            .map_err(|e| {
                tracing::error!("Failed to save empty workbook: {}", e);
                e
            })?;
        return Ok(0);
    }

    // Get field names from first row
    let field_names: Vec<String> = if let Some(first_row) = data.first() {
        first_row.fields.keys().cloned().collect()
    } else {
        vec![]
    };

    // Create formats if styling is enabled
    let (header_format, data_format_odd, data_format_even) = if config.apply_styling {
        // Header format: dark blue background + white bold text
        let header = Format::new()
            .set_background_color(Color::RGB(0x4472C4))
            .set_font_color(Color::White)
            .set_bold()
            .set_border(FormatBorder::Thin)
            .set_border_color(Color::Black);
        
        // Odd row format: white background
        let odd = Format::new()
            .set_background_color(Color::White)
            .set_border(FormatBorder::Thin)
            .set_border_color(Color::Black);
        
        // Even row format: light gray background (zebra stripe)
        let even = Format::new()
            .set_background_color(Color::RGB(0xF2F2F2))
            .set_border(FormatBorder::Thin)
            .set_border_color(Color::Black);
        
        (Some(header), Some(odd), Some(even))
    } else {
        (None, None, None)
    };

    let mut row_idx = 0u32;

    // Write header
    if config.include_header {
        for (col_idx, field_name) in field_names.iter().enumerate() {
            if let Some(ref fmt) = header_format {
                worksheet.write_string_with_format(row_idx, col_idx as u16, field_name, fmt)?;
            } else {
                worksheet.write_string(row_idx, col_idx as u16, field_name)?;
            }
        }
        row_idx += 1;
    }

    // Calculate column widths based on content
    let mut col_widths: Vec<f64> = vec![8.0; field_names.len()]; // Default width 8
    
    // Consider header width
    if config.include_header {
        for (col_idx, field_name) in field_names.iter().enumerate() {
            col_widths[col_idx] = col_widths[col_idx].max(calculate_column_width(field_name));
        }
    }

    // Write data rows
    for (i, row) in data.iter().enumerate() {
        // Determine format for this row (zebra stripe)
        let row_format = if (i % 2) == 0 {
            data_format_odd.as_ref()
        } else {
            data_format_even.as_ref()
        };
        
        for (col_idx, field_name) in field_names.iter().enumerate() {
            let value = row.fields.get(field_name).map(|v| v.as_str()).unwrap_or("");
            
            // Update column width calculation
            col_widths[col_idx] = col_widths[col_idx].max(calculate_column_width(value));
            
            if let Some(fmt) = row_format {
                worksheet.write_string_with_format(row_idx, col_idx as u16, value, fmt)?;
            } else {
                worksheet.write_string(row_idx, col_idx as u16, value)?;
            }
        }
        row_idx += 1;

        // Send progress every 100 rows
        if i % 100 == 0 || i == total_rows - 1 {
            let _ = window.emit(
                "export-progress",
                ExportProgress {
                    current: i + 1,
                    total: total_rows,
                    message: format!("正在写入 Excel... ({}/{})", i + 1, total_rows),
                },
            );
        }
    }

    // Apply column widths (clamped to min 8, max 50)
    for (col_idx, width) in col_widths.iter().enumerate() {
        let final_width = width.clamp(8.0, 50.0);
        worksheet.set_column_width(col_idx as u16, final_width)?;
    }

    tracing::info!("Saving workbook to: {}", file_path);
    workbook.save(file_path)
        .map_err(|e| {
            tracing::error!("Failed to save workbook: {}", e);
            e
        })?;
    
    tracing::info!("Excel export completed successfully, {} rows exported", total_rows);
    Ok(total_rows)
}

/// Calculate column width based on content
/// Formula: character_count * 1.2 + 2
/// Chinese characters count as 2 characters width
fn calculate_column_width(text: &str) -> f64 {
    let mut width = 0.0;
    for c in text.chars() {
        // Chinese and other wide characters
        if c.is_ascii() {
            width += 1.0;
        } else {
            width += 2.0;  // Chinese characters are wider
        }
    }
    width * 1.2 + 2.0
}

/// Export data to CSV file
async fn export_to_csv(
    file_path: &str,
    data: &[QueryRow],
    config: &FileExportConfig,
    window: &Window,
) -> Result<usize, Box<dyn std::error::Error>> {
    use std::fs::File;

    let total_rows = data.len();
    if total_rows == 0 {
        File::create(file_path)?;
        return Ok(0);
    }

    // Get field names from first row
    let field_names: Vec<String> = if let Some(first_row) = data.first() {
        first_row.fields.keys().cloned().collect()
    } else {
        vec![]
    };

    let delimiter = config.delimiter.as_char();

    // Create CSV writer
    let file = File::create(file_path)?;
    let mut writer = csv::WriterBuilder::new()
        .delimiter(delimiter)
        .from_writer(file);

    // Write header
    if config.include_header {
        writer.write_record(&field_names)?;
    }

    // Write data rows
    for (i, row) in data.iter().enumerate() {
        let record: Vec<String> = field_names
            .iter()
            .map(|field| row.fields.get(field).cloned().unwrap_or_default())
            .collect();
        writer.write_record(&record)?;

        // Send progress every 100 rows
        if i % 100 == 0 || i == total_rows - 1 {
            let _ = window.emit(
                "export-progress",
                ExportProgress {
                    current: i + 1,
                    total: total_rows,
                    message: format!("正在写入 CSV... ({}/{})", i + 1, total_rows),
                },
            );
        }
    }

    writer.flush()?;

    // Handle encoding if needed
    match config.encoding {
        FileEncoding::Utf8 => {
            // CSV writer already writes UTF-8 by default
        }
        FileEncoding::Gbk => {
            // Read the file and convert to GBK
            let content = std::fs::read_to_string(file_path)?;
            let (gbk_bytes, _, had_errors) = encoding_rs::GBK.encode(&content);
            if had_errors {
                return Err("Failed to encode to GBK".into());
            }
            std::fs::write(file_path, gbk_bytes)?;
        }
    }

    Ok(total_rows)
}
