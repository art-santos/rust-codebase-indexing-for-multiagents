pub mod types;
#[cfg(test)]
pub mod tests;

use std::path::Path;
use crate::error::{Result, OpencodeConfigError};
use crate::storage::{SqliteStorage, Storage};
use crate::cli::commands::resolve_buffer;
use crate::cli::output::{OutputFormat, format_peek};

use self::types::{
    PreparePeekConfigInput, PreparePeekConfigOutput,
    FormatPeekOutputInput, FormatPeekOutputResult,
};

/// Pure function to validate and prepare the input configuration for peek
pub fn prepare_peek_config(input: PreparePeekConfigInput) -> std::result::Result<PreparePeekConfigOutput, OpencodeConfigError> {
    if input.identifier.trim().is_empty() {
        return Err(OpencodeConfigError::EmptyWhitespace);
    }
    Ok(PreparePeekConfigOutput {
        identifier: input.identifier.trim().to_string(),
        start: input.start,
        end: input.end,
    })
}

/// Pure function to format the output data for peek
pub fn format_peek_output(input: FormatPeekOutputInput) -> FormatPeekOutputResult {
    FormatPeekOutputResult {
        output_message: format_peek(&input.content, input.start, input.end, input.format),
    }
}

/// Relocated async execution handler for peek
pub async fn cmd_peek(
    db_path: &Path,
    config: PreparePeekConfigOutput,
    format: OutputFormat,
) -> Result<String> {
    let storage = SqliteStorage::open(db_path).await?;
    let buffer = resolve_buffer(&storage, &config.identifier).await?;

    let end = config.end.unwrap_or(config.start + 3000).min(buffer.content.len());
    let start = config.start.min(buffer.content.len());

    let content = buffer.slice(start, end).unwrap_or("");
    let output_input = FormatPeekOutputInput {
        content: content.to_string(),
        start,
        end,
        format,
    };
    Ok(format_peek_output(output_input).output_message)
}
