pub mod types;
#[cfg(test)]
pub mod tests;

use std::path::Path;
use crate::error::{Result, OpencodeConfigError};
use crate::storage::{SqliteStorage, Storage};
use crate::cli::commands::resolve_buffer;
use crate::cli::output::{OutputFormat, format_buffer};

use self::types::{
    PrepareShowBufferConfigInput, PrepareShowBufferConfigOutput,
    FormatShowBufferOutputInput, FormatShowBufferOutputResult,
};

/// Pure function to validate and prepare the input configuration for show_buffer
pub fn prepare_show_buffer_config(input: PrepareShowBufferConfigInput) -> std::result::Result<PrepareShowBufferConfigOutput, OpencodeConfigError> {
    if input.identifier.trim().is_empty() {
        return Err(OpencodeConfigError::EmptyWhitespace);
    }
    Ok(PrepareShowBufferConfigOutput {
        identifier: input.identifier.trim().to_string(),
        chunks: input.chunks,
    })
}

/// Pure function to format the output data for show_buffer
pub fn format_show_buffer_output(input: FormatShowBufferOutputInput) -> FormatShowBufferOutputResult {
    FormatShowBufferOutputResult {
        output_message: format_buffer(&input.buffer, input.chunks.as_deref(), input.format),
    }
}

/// Relocated async execution handler for show_buffer
pub async fn cmd_show_buffer(
    db_path: &Path,
    config: PrepareShowBufferConfigOutput,
    format: OutputFormat,
) -> Result<String> {
    let storage = SqliteStorage::open(db_path).await?;
    let buffer = resolve_buffer(&storage, &config.identifier).await?;

    let chunks = if config.chunks {
        Some(storage.get_chunks(buffer.id.unwrap_or(0)).await?)
    } else {
        None
    };

    let output_input = FormatShowBufferOutputInput {
        buffer,
        chunks,
        format,
    };
    Ok(format_show_buffer_output(output_input).output_message)
}
