pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for explore

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareExploreConfigInput, PrepareExploreConfigOutput,
    FormatExploreOutputInput, FormatExploreOutputResult,
};

/// Pure function to validate and prepare the input configuration for explore
pub fn prepare_explore_config(input: PrepareExploreConfigInput) -> std::result::Result<PrepareExploreConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareExploreConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareExploreConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for explore
pub fn format_explore_output(input: FormatExploreOutputInput) -> FormatExploreOutputResult {
    if input.success {
        FormatExploreOutputResult {
            output_message: format!("Explore completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatExploreOutputResult {
            output_message: format!("Explore failed to process items."),
        }
    }
}
