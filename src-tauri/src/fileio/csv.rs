// CSV file reader and writer implementation
// Uses csv crate for reading and writing

use csv::{ReaderBuilder, WriterBuilder};
use thiserror::Error;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read};
use serde_json::Value;

/// CSV error types
#[derive(Error, Debug)]
pub enum CsvError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("CSV error: {0}")]
    Csv(#[from] csv::Error),
    #[error("Encoding error: {0}")]
    Encoding(String),
    #[error("File not found: {0}")]
    FileNotFound(String),
    #[error("Invalid delimiter")]
    InvalidDelimiter,
}

/// CSV reader
pub struct CsvReader {
    path: String,
    delimiter: u8,
    has_header: bool,
    encoding: String,
}

impl CsvReader {
    /// Create a new CSV reader
    pub fn new(path: String) -> Self {
        Self {
            path,
            delimiter: b',',
            has_header: true,
            encoding: "utf-8".to_string(),
        }
    }
    
    /// Set the delimiter
    pub fn with_delimiter(mut self, delimiter: char) -> Self {
        self.delimiter = delimiter as u8;
        self
    }
    
    /// Set whether the file has a header
    pub fn with_header(mut self, has_header: bool) -> Self {
        self.has_header = has_header;
        self
    }

    /// Set the encoding (e.g., "utf-8", "gbk", "gb18030")
    pub fn with_encoding(mut self, encoding: String) -> Self {
        self.encoding = encoding.to_lowercase();
        self
    }
    
    /// Read the CSV file
    pub fn read(&self) -> Result<CsvData, CsvError> {
        let file = File::open(&self.path)?;

        // Handle different encodings
        let mut buf = Vec::new();
        BufReader::new(file).read_to_end(&mut buf)?;

        let content = match self.encoding.as_str() {
            "utf-8" | "utf8" => String::from_utf8(buf)
                .map_err(|e| CsvError::Encoding(format!("UTF-8 decode error: {}", e)))?,
            "gbk" | "gb18030" => {
                let (decoded, _, _) = encoding_rs::GBK.decode(&buf);
                decoded.to_string()
            }
            encoding => {
                return Err(CsvError::Encoding(format!("Unsupported encoding: {}", encoding)));
            }
        };

        let mut csv_reader = ReaderBuilder::new()
            .delimiter(self.delimiter)
            .has_headers(self.has_header)
            .from_reader(content.as_bytes());

        let mut headers = Vec::new();
        if self.has_header {
            for result in csv_reader.headers()? {
                headers.push(result.to_string());
            }
        }

        let mut rows = Vec::new();
        for result in csv_reader.records() {
            let record = result?;
            let mut row = Vec::new();
            for field in record.iter() {
                row.push(Value::String(field.to_string()));
            }
            rows.push(row);
        }

        Ok(CsvData { headers, rows })
    }
}

/// CSV data
pub struct CsvData {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<Value>>,
}

impl CsvData {
    /// Get the number of rows
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }
    
    /// Get the number of columns
    pub fn column_count(&self) -> usize {
        self.headers.len()
    }
}

/// CSV writer
pub struct CsvWriter {
    path: String,
    delimiter: u8,
    has_header: bool,
}

impl CsvWriter {
    /// Create a new CSV writer
    pub fn new(path: String) -> Self {
        Self {
            path,
            delimiter: b',',
            has_header: true,
        }
    }
    
    /// Set the delimiter
    pub fn with_delimiter(mut self, delimiter: char) -> Self {
        self.delimiter = delimiter as u8;
        self
    }
    
    /// Set whether to write a header
    pub fn with_header(mut self, has_header: bool) -> Self {
        self.has_header = has_header;
        self
    }
    
    /// Write CSV data to file
    pub fn write(&self, data: &CsvData) -> Result<(), CsvError> {
        let file = File::create(&self.path)?;
        let writer = BufWriter::new(file);
        
        let mut csv_writer = WriterBuilder::new()
            .delimiter(self.delimiter)
            .has_headers(self.has_header)
            .from_writer(writer);
        
        // Write headers if present
        if self.has_header && !data.headers.is_empty() {
            csv_writer.write_record(&data.headers)?;
        }
        
        // Write rows
        for row in &data.rows {
            let record: Vec<String> = row
                .iter()
                .map(|v| match v {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    Value::Bool(b) => b.to_string(),
                    Value::Null => String::new(),
                    _ => String::new(),
                })
                .collect();
            csv_writer.write_record(&record)?;
        }
        
        csv_writer.flush()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_csv_reader_creation() {
        let reader = CsvReader::new("test.csv".to_string());
        assert_eq!(reader.path, "test.csv");
    }
    
    #[test]
    fn test_csv_writer_creation() {
        let writer = CsvWriter::new("output.csv".to_string());
        assert_eq!(writer.path, "output.csv");
    }
}
