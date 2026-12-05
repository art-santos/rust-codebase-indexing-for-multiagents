pub mod types;
#[cfg(test)]
pub mod tests;

use std::path::Path;
use crate::error::{Result, OpencodeConfigError};
use crate::storage::{SqliteStorage, Storage};
use crate::cli::commands::open_storage;
use crate::cli::output::{OutputFormat, format_buffer_list};

use self::types::{
    PrepareListBuffersConfigInput, PrepareListBuffersConfigOutput,
    FormatListBuffersOutputInput, FormatListBuffersOutputResult,
};

/// Pure function to validate and prepare the input configuration for list_buffers
pub fn prepare_list_buffers_config(_input: PrepareListBuffersConfigInput) -> std::result::Result<PrepareListBuffersConfigOutput, OpencodeConfigError> {
    Ok(PrepareListBuffersConfigOutput {})
}

/// Pure function to format the output data for list_buffers
pub fn format_list_buffers_output(input: FormatListBuffersOutputInput) -> FormatListBuffersOutputResult {
    FormatListBuffersOutputResult {
        output_message: format_buffer_list(&input.buffers, input.format),
    }
}

/// Relocated async execution handler for list_buffers
pub async fn cmd_list_buffers(
    db_path: &Path,
    _config: PrepareListBuffersConfigOutput,
    format: OutputFormat,
) -> Result<String> {
    let storage = open_storage(db_path).await?;
    let buffers = storage.list_buffers().await?;
    let output_input = FormatListBuffersOutputInput {
        buffers,
        format,
    };
    Ok(format_list_buffers_output(output_input).output_message)
}
