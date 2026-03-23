// Excel file reader and writer implementation
// Uses calamine for reading and rust_xlsxwriter for writing

use calamine::{Reader, Xlsx, DataType};
use rust_xlsxwriter::Workbook;
use thiserror::Error;
use serde_json::Value;

/// Excel error types
#[derive(Error, Debug)]
pub enum ExcelError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Calamine error: {0}")]
    Calamine(#[from] calamine::Error),
    #[error("XlsxWriter error: {0}")]
    XlsxWriter(#[from] rust_xlsxwriter::XlsxError),
    #[error("File not found: {0}")]
    FileNotFound(String),
    #[error("Invalid sheet: {0}")]
    InvalidSheet(String),
    #[error("Sheet not found: {0}")]
    SheetNotFound(String),
    #[error("Invalid data format")]
    InvalidDataFormat,
}

/// Excel reader
pub struct ExcelReader {
    path: String,
}

impl ExcelReader {
    /// Create a new Excel reader
    pub fn new(path: String) -> Self {
        Self { path }
    }
    
    /// Open the Excel file
    pub fn open(&self) -> Result<ExcelReaderHandle, ExcelError> {
        let file = std::fs::File::open(&self.path)
            .map_err(|e| ExcelError::Io(std::io::Error::new(std::io::ErrorKind::NotFound, e.to_string())))?;
        let reader = std::io::BufReader::new(file);
        let workbook: Xlsx<std::io::BufReader<std::fs::File>> = Xlsx::new(reader)
            .map_err(|e| ExcelError::Calamine(calamine::Error::Xlsx(e)))?;

        let sheet_names: Vec<String> = workbook
            .sheet_names()
            .into_iter()
            .collect();

        Ok(ExcelReaderHandle {
            path: self.path.clone(),
            workbook,
            sheet_names,
        })
    }
}

/// Handle for an open Excel file
pub struct ExcelReaderHandle {
    path: String,
    workbook: Xlsx<std::io::BufReader<std::fs::File>>,
    sheet_names: Vec<String>,
}

impl ExcelReaderHandle {
    /// Get list of sheet names
    pub fn sheet_names(&self) -> &[String] {
        &self.sheet_names
    }
    
    /// Read data from a sheet
    pub fn read_sheet(&mut self, sheet_name: &str) -> Result<Vec<Vec<Value>>, ExcelError> {
        if !self.sheet_names.contains(&sheet_name.to_string()) {
            return Err(ExcelError::SheetNotFound(sheet_name.to_string()));
        }

        let range = self.workbook.worksheet_range(sheet_name)
            .ok_or_else(|| ExcelError::SheetNotFound(sheet_name.to_string()))?
            .map_err(|e| ExcelError::Calamine(calamine::Error::Xlsx(e)))?;

        let mut data = Vec::new();

        for row in range.rows() {
            let mut row_data = Vec::new();
            for cell in row {
                let value = match cell {
                    DataType::Empty => Value::Null,
                    DataType::String(s) => Value::String(s.clone()),
                    DataType::Float(f) => Value::Number(serde_json::Number::from_f64(*f).unwrap_or(serde_json::Number::from(0))),
                    DataType::Int(i) => Value::Number(serde_json::Number::from(*i)),
                    DataType::Bool(b) => Value::Bool(*b),
                    DataType::DateTime(dt) => Value::String(dt.to_string()),
                    DataType::Duration(d) => Value::String(d.to_string()),
                    DataType::DateTimeIso(s) => Value::String(s.clone()),
                    DataType::DurationIso(s) => Value::String(s.clone()),
                    DataType::Error(e) => Value::String(format!("ERROR: {}", e)),
                };
                row_data.push(value);
            }
            data.push(row_data);
        }

        Ok(data)
    }
    
    /// Close the Excel file
    pub fn close(self) {
        // The workbook will be dropped automatically
    }
}

/// Excel writer
pub struct ExcelWriter {
    path: String,
}

impl ExcelWriter {
    /// Create a new Excel writer
    pub fn new(path: String) -> Self {
        Self { path }
    }
    
    /// Create a new Excel file
    pub fn create(&self) -> Result<ExcelWriterHandle, ExcelError> {
        let workbook = Workbook::new();
        
        Ok(ExcelWriterHandle {
            path: self.path.clone(),
            workbook,
        })
    }
}

/// Handle for creating an Excel file
pub struct ExcelWriterHandle {
    path: String,
    workbook: Workbook,
}

impl ExcelWriterHandle {
    /// Add a new sheet
    pub fn add_sheet(&mut self, sheet_name: &str) -> Result<(), ExcelError> {
        self.workbook.add_worksheet().set_name(sheet_name)?;
        Ok(())
    }
    
    /// Write data to the current sheet
    pub fn write_data(&mut self, data: &[Vec<Value>]) -> Result<(), ExcelError> {
        let sheet = self.workbook.worksheet_from_index(0)?;
        
        for (row_idx, row) in data.iter().enumerate() {
            for (col_idx, cell) in row.iter().enumerate() {
                let value = match cell {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    Value::Bool(b) => b.to_string(),
                    Value::Null => String::new(),
                    _ => String::new(),
                };
                sheet.write_string(row_idx as u32, col_idx as u16, &value)?;
            }
        }
        
        Ok(())
    }
    
    /// Save the Excel file
    pub fn save(mut self) -> Result<(), ExcelError> {
        self.workbook.save(&self.path)?;
        Ok(())
    }
    
    /// Close and save the file
    pub fn close(self) -> Result<(), ExcelError> {
        self.save()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_excel_reader_creation() {
        let reader = ExcelReader::new("test.xlsx".to_string());
        assert_eq!(reader.path, "test.xlsx");
    }
    
    #[test]
    fn test_excel_writer_creation() {
        let writer = ExcelWriter::new("output.xlsx".to_string());
        assert_eq!(writer.path, "output.xlsx");
    }
}
