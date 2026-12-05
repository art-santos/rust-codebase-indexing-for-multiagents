pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for tree

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareTreeConfigInput, PrepareTreeConfigOutput,
    FormatTreeOutputInput, FormatTreeOutputResult,
};

/// Pure function to validate and prepare the input configuration for tree
pub fn prepare_tree_config(input: PrepareTreeConfigInput) -> std::result::Result<PrepareTreeConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareTreeConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareTreeConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for tree
pub fn format_tree_output(input: FormatTreeOutputInput) -> FormatTreeOutputResult {
    if input.success {
        FormatTreeOutputResult {
            output_message: format!("Tree completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatTreeOutputResult {
            output_message: format!("Tree failed to process items."),
        }
    }
}
