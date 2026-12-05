pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for tree_index_all

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareTreeIndexAllConfigInput, PrepareTreeIndexAllConfigOutput,
    FormatTreeIndexAllOutputInput, FormatTreeIndexAllOutputResult,
};

/// Pure function to validate and prepare the input configuration for tree_index_all
pub fn prepare_tree_index_all_config(input: PrepareTreeIndexAllConfigInput) -> std::result::Result<PrepareTreeIndexAllConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareTreeIndexAllConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareTreeIndexAllConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for tree_index_all
pub fn format_tree_index_all_output(input: FormatTreeIndexAllOutputInput) -> FormatTreeIndexAllOutputResult {
    if input.success {
        FormatTreeIndexAllOutputResult {
            output_message: format!("TreeIndexAll completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatTreeIndexAllOutputResult {
            output_message: format!("TreeIndexAll failed to process items."),
        }
    }
}
