pub mod types;
#[cfg(test)]
pub mod tests;

use std::path::Path;
use crate::error::{CommandError, Result, OpencodeConfigError};
use crate::storage::Storage;
use crate::cli::commands::{open_storage, resolve_buffer};
use crate::cli::output::OutputFormat;

use self::types::{
    PrepareDeleteBufferConfigInput, PrepareDeleteBufferConfigOutput,
    FormatDeleteBufferOutputInput, FormatDeleteBufferOutputResult,
};

/// Pure function to validate and prepare the input configuration for delete_buffer
pub fn prepare_delete_buffer_config(input: PrepareDeleteBufferConfigInput) -> std::result::Result<PrepareDeleteBufferConfigOutput, OpencodeConfigError> {
    if input.identifier.trim().is_empty() {
        return Err(OpencodeConfigError::EmptyWhitespace);
    }
    Ok(PrepareDeleteBufferConfigOutput {
        identifier: input.identifier.trim().to_string(),
        yes: input.yes,
    })
}

/// Pure function to format the output data for delete_buffer
pub fn format_delete_buffer_output(input: FormatDeleteBufferOutputInput) -> FormatDeleteBufferOutputResult {
    FormatDeleteBufferOutputResult {
        output_message: format!("Deleted buffer: {}\n", input.buffer_name),
    }
}

/// Relocated async execution handler for delete_buffer
pub async fn cmd_delete_buffer(
    db_path: &Path,
    config: PrepareDeleteBufferConfigOutput,
    _format: OutputFormat,
) -> Result<String> {
    if !config.yes {
        return Err(
            CommandError::ExecutionFailed("Use --yes to confirm deletion.".to_string()).into(),
        );
    }

    let mut storage = open_storage(db_path).await?;
    let buffer = resolve_buffer(&storage, &config.identifier).await?;
    let buffer_id = buffer.id.unwrap_or(0);
    let buffer_name = buffer.name.unwrap_or_else(|| format!("{buffer_id}"));

    storage.delete_buffer(buffer_id).await?;

    // Update context
    if let Some(mut context) = storage.load_context().await? {
        context.remove_buffer(buffer_id);
        storage.save_context(&context).await?;
    }

    let output_input = FormatDeleteBufferOutputInput {
        buffer_name,
    };
    Ok(format_delete_buffer_output(output_input).output_message)
}
