pub mod types;
#[cfg(test)]
pub mod tests;

use std::path::Path;
use std::io::{self, Read};
use crate::error::{CommandError, Result, OpencodeConfigError};
use crate::core::Buffer;
use crate::storage::Storage;
use crate::cli::commands::open_storage;
use crate::cli::output::OutputFormat;

use self::types::{
    PrepareAddBufferConfigInput, PrepareAddBufferConfigOutput,
    FormatAddBufferOutputInput, FormatAddBufferOutputResult,
};

/// Pure function to validate and prepare the input configuration for add_buffer
pub fn prepare_add_buffer_config(input: PrepareAddBufferConfigInput) -> std::result::Result<PrepareAddBufferConfigOutput, OpencodeConfigError> {
    if input.name.trim().is_empty() {
        return Err(OpencodeConfigError::EmptyWhitespace);
    }
    Ok(PrepareAddBufferConfigOutput {
        name: input.name.trim().to_string(),
        content: input.content,
    })
}

/// Pure function to format the output data for add_buffer
pub fn format_add_buffer_output(input: FormatAddBufferOutputInput) -> FormatAddBufferOutputResult {
    match input.format {
        OutputFormat::Text => FormatAddBufferOutputResult {
            output_message: format!(
                "Added buffer '{}' (ID: {}, {} bytes)\n",
                input.name, input.buffer_id, input.size
            ),
        },
        OutputFormat::Json | OutputFormat::Ndjson => {
            let result = serde_json::json!({
                "buffer_id": input.buffer_id,
                "name": input.name,
                "size": input.size,
            });
            FormatAddBufferOutputResult {
                output_message: serde_json::to_string_pretty(&result).unwrap_or_default(),
            }
        }
    }
}

/// Relocated async execution handler for add_buffer
pub async fn cmd_add_buffer(
    db_path: &Path,
    config: PrepareAddBufferConfigOutput,
    format: OutputFormat,
) -> Result<String> {
    let mut storage = open_storage(db_path).await?;

    // Read content from stdin if not provided
    let content = if let Some(c) = config.content {
        c
    } else {
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer).map_err(|e| {
            CommandError::ExecutionFailed(format!("Failed to read from stdin: {e}"))
        })?;
        buffer
    };

    let buffer = Buffer::from_named(config.name.clone(), content.clone());
    let buffer_id = storage.add_buffer(&buffer).await?;

    // Update context
    if let Some(mut context) = storage.load_context().await? {
        context.add_buffer(buffer_id);
        storage.save_context(&context).await?;
    }

    let output_input = FormatAddBufferOutputInput {
        name: config.name,
        buffer_id,
        size: content.len(),
        format,
    };
    Ok(format_add_buffer_output(output_input).output_message)
}
