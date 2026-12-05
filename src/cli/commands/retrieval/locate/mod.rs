pub mod types;
#[cfg(test)]
pub mod tests;

use std::path::Path;
use crate::error::{Result, OpencodeConfigError, StorageError};
use crate::storage::{SqliteStorage, Storage};
use crate::cli::output::OutputFormat;

use self::types::{
    PrepareLocateConfigInput, PrepareLocateConfigOutput,
    FormatLocateOutputInput, FormatLocateOutputResult,
};

/// Pure function to validate and prepare the input configuration for locate
pub fn prepare_locate_config(input: PrepareLocateConfigInput) -> std::result::Result<PrepareLocateConfigOutput, OpencodeConfigError> {
    if input.pattern.trim().is_empty() {
        return Err(OpencodeConfigError::EmptyWhitespace);
    }
    Ok(PrepareLocateConfigOutput {
        pattern: input.pattern.trim().to_string(),
    })
}

/// Pure function to format the output data for locate
pub fn format_locate_output(input: FormatLocateOutputInput) -> FormatLocateOutputResult {
    match input.format {
        OutputFormat::Text => {
            if input.paths.is_empty() {
                FormatLocateOutputResult {
                    output_message: format!("No files found matching the pattern: {}\n", input.pattern),
                }
            } else {
                FormatLocateOutputResult {
                    output_message: input.paths.join("\n") + "\n",
                }
            }
        }
        OutputFormat::Json | OutputFormat::Ndjson => FormatLocateOutputResult {
            output_message: serde_json::to_string_pretty(&input.paths).unwrap_or_default(),
        },
    }
}

/// Relocated async execution handler for locate
pub async fn cmd_locate(
    db_path: &Path,
    config: PrepareLocateConfigOutput,
    format: OutputFormat,
) -> Result<String> {
    let storage = SqliteStorage::open(db_path).await?;
    
    // SQLite GLOB is case-sensitive and perfectly conforms to standard glob pattern matching
    let mut stmt = storage.conn.prepare(
        "SELECT DISTINCT source_path FROM buffers WHERE source_path GLOB ? OR name GLOB ? ORDER BY source_path ASC"
    ).await.map_err(|e| StorageError::Database(e.to_string()))?;

    let mut rows = stmt.query(libsql::params![config.pattern.clone(), config.pattern.clone()])
        .await
        .map_err(|e| StorageError::Database(e.to_string()))?;

    let mut paths = Vec::new();
    while let Some(row) = rows.next().await.map_err(|e| StorageError::Database(e.to_string()))? {
        if let Ok(Some(path_str)) = row.get::<Option<String>>(0) {
            paths.push(path_str);
        }
    }

    let output_input = FormatLocateOutputInput {
        paths,
        pattern: config.pattern,
        format,
    };
    Ok(format_locate_output(output_input).output_message)
}
