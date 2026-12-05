pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for tree_query

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareTreeQueryConfigInput, PrepareTreeQueryConfigOutput,
    FormatTreeQueryOutputInput, FormatTreeQueryOutputResult,
};

/// Pure function to validate and prepare the input configuration for tree_query
pub fn prepare_tree_query_config(input: PrepareTreeQueryConfigInput) -> std::result::Result<PrepareTreeQueryConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareTreeQueryConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareTreeQueryConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for tree_query
pub fn format_tree_query_output(input: FormatTreeQueryOutputInput) -> FormatTreeQueryOutputResult {
    if input.success {
        FormatTreeQueryOutputResult {
            output_message: format!("TreeQuery completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatTreeQueryOutputResult {
            output_message: format!("TreeQuery failed to process items."),
        }
    }
}
