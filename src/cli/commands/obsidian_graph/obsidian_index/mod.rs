pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for obsidian_index

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareObsidianIndexConfigInput, PrepareObsidianIndexConfigOutput,
    FormatObsidianIndexOutputInput, FormatObsidianIndexOutputResult,
};

/// Pure function to validate and prepare the input configuration for obsidian_index
pub fn prepare_obsidian_index_config(input: PrepareObsidianIndexConfigInput) -> std::result::Result<PrepareObsidianIndexConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareObsidianIndexConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareObsidianIndexConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for obsidian_index
pub fn format_obsidian_index_output(input: FormatObsidianIndexOutputInput) -> FormatObsidianIndexOutputResult {
    if input.success {
        FormatObsidianIndexOutputResult {
            output_message: format!("ObsidianIndex completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatObsidianIndexOutputResult {
            output_message: format!("ObsidianIndex failed to process items."),
        }
    }
}
