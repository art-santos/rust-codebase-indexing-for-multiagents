pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for obsidian_query

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareObsidianQueryConfigInput, PrepareObsidianQueryConfigOutput,
    FormatObsidianQueryOutputInput, FormatObsidianQueryOutputResult,
};

/// Pure function to validate and prepare the input configuration for obsidian_query
pub fn prepare_obsidian_query_config(input: PrepareObsidianQueryConfigInput) -> std::result::Result<PrepareObsidianQueryConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareObsidianQueryConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareObsidianQueryConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for obsidian_query
pub fn format_obsidian_query_output(input: FormatObsidianQueryOutputInput) -> FormatObsidianQueryOutputResult {
    if input.success {
        FormatObsidianQueryOutputResult {
            output_message: format!("ObsidianQuery completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatObsidianQueryOutputResult {
            output_message: format!("ObsidianQuery failed to process items."),
        }
    }
}
