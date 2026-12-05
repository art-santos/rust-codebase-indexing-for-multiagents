pub mod types;
#[cfg(test)]
pub mod tests;

use std::path::Path;
use crate::error::{CommandError, Result, OpencodeConfigError};
use crate::storage::{SqliteStorage, Storage};
use crate::cli::commands::resolve_buffer;
use crate::cli::output::{OutputFormat, format_chunk_indices};

use self::types::{
    PrepareChunkIndicesConfigInput, PrepareChunkIndicesConfigOutput,
    FormatChunkIndicesOutputInput, FormatChunkIndicesOutputResult,
};

/// Pure function to validate and prepare the input configuration for chunk_indices
pub fn prepare_chunk_indices_config(input: PrepareChunkIndicesConfigInput) -> std::result::Result<PrepareChunkIndicesConfigOutput, OpencodeConfigError> {
    if input.identifier.trim().is_empty() {
        return Err(OpencodeConfigError::EmptyWhitespace);
    }
    if input.chunk_size == 0 || input.overlap >= input.chunk_size {
        return Err(OpencodeConfigError::EmptyWhitespace);
    }
    Ok(PrepareChunkIndicesConfigOutput {
        identifier: input.identifier.trim().to_string(),
        chunk_size: input.chunk_size,
        overlap: input.overlap,
    })
}

/// Pure function to format the output data for chunk_indices
pub fn format_chunk_indices_output(input: FormatChunkIndicesOutputInput) -> FormatChunkIndicesOutputResult {
    FormatChunkIndicesOutputResult {
        output_message: format_chunk_indices(&input.indices, input.format),
    }
}

/// Relocated async execution handler for chunk_indices
pub async fn cmd_chunk_indices(
    db_path: &Path,
    config: PrepareChunkIndicesConfigOutput,
    format: OutputFormat,
) -> Result<String> {
    let storage = SqliteStorage::open(db_path).await?;
    let buffer = resolve_buffer(&storage, &config.identifier).await?;

    let content_len = buffer.content.len();
    let mut indices = Vec::new();

    let step = config.chunk_size - config.overlap;
    let mut start = 0;

    while start < content_len {
        let end = (start + config.chunk_size).min(content_len);
        indices.push((start, end));
        if end >= content_len {
            break;
        }
        start += step;
    }

    let output_input = FormatChunkIndicesOutputInput {
        indices,
        format,
    };
    Ok(format_chunk_indices_output(output_input).output_message)
}
