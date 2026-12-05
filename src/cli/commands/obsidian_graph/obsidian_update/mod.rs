pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for obsidian_update

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareObsidianUpdateConfigInput, PrepareObsidianUpdateConfigOutput,
    FormatObsidianUpdateOutputInput, FormatObsidianUpdateOutputResult,
};

/// Pure function to validate and prepare the input configuration for obsidian_update
pub fn prepare_obsidian_update_config(input: PrepareObsidianUpdateConfigInput) -> std::result::Result<PrepareObsidianUpdateConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareObsidianUpdateConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareObsidianUpdateConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for obsidian_update
pub fn format_obsidian_update_output(input: FormatObsidianUpdateOutputInput) -> FormatObsidianUpdateOutputResult {
    if input.success {
        FormatObsidianUpdateOutputResult {
            output_message: format!("ObsidianUpdate completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatObsidianUpdateOutputResult {
            output_message: format!("ObsidianUpdate failed to process items."),
        }
    }
}
