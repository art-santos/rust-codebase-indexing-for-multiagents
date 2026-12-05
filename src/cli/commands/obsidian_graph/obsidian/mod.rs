pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for obsidian

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareObsidianConfigInput, PrepareObsidianConfigOutput,
    FormatObsidianOutputInput, FormatObsidianOutputResult,
};

/// Pure function to validate and prepare the input configuration for obsidian
pub fn prepare_obsidian_config(input: PrepareObsidianConfigInput) -> std::result::Result<PrepareObsidianConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareObsidianConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareObsidianConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for obsidian
pub fn format_obsidian_output(input: FormatObsidianOutputInput) -> FormatObsidianOutputResult {
    if input.success {
        FormatObsidianOutputResult {
            output_message: format!("Obsidian completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatObsidianOutputResult {
            output_message: format!("Obsidian failed to process items."),
        }
    }
}
