pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for tree_update

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareTreeUpdateConfigInput, PrepareTreeUpdateConfigOutput,
    FormatTreeUpdateOutputInput, FormatTreeUpdateOutputResult,
};

/// Pure function to validate and prepare the input configuration for tree_update
pub fn prepare_tree_update_config(input: PrepareTreeUpdateConfigInput) -> std::result::Result<PrepareTreeUpdateConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareTreeUpdateConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareTreeUpdateConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for tree_update
pub fn format_tree_update_output(input: FormatTreeUpdateOutputInput) -> FormatTreeUpdateOutputResult {
    if input.success {
        FormatTreeUpdateOutputResult {
            output_message: format!("TreeUpdate completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatTreeUpdateOutputResult {
            output_message: format!("TreeUpdate failed to process items."),
        }
    }
}
