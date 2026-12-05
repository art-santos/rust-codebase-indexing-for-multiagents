pub mod types;
#[cfg(test)]
pub mod tests;




/// Pure function to validate and prepare the input configuration for tree_merge

// --- Pure Functions ---

use crate::error::OpencodeConfigError;
use self::types::{
    PrepareTreeMergeConfigInput, PrepareTreeMergeConfigOutput,
    FormatTreeMergeOutputInput, FormatTreeMergeOutputResult,
};

/// Pure function to validate and prepare the input configuration for tree_merge
pub fn prepare_tree_merge_config(input: PrepareTreeMergeConfigInput) -> std::result::Result<PrepareTreeMergeConfigOutput, OpencodeConfigError> {
    match input.raw_input.as_deref() {
        Some(val) if !val.trim().is_empty() => Ok(PrepareTreeMergeConfigOutput {
            validated_config: val.trim().to_string(),
        }),
        Some(_) => Err(OpencodeConfigError::EmptyWhitespace),
        None => Ok(PrepareTreeMergeConfigOutput {
            validated_config: "default_config".to_string(),
        }),
    }
}

/// Pure function to format the output data for tree_merge
pub fn format_tree_merge_output(input: FormatTreeMergeOutputInput) -> FormatTreeMergeOutputResult {
    if input.success {
        FormatTreeMergeOutputResult {
            output_message: format!("TreeMerge completed successfully. Processed {} items.", input.metrics),
        }
    } else {
        FormatTreeMergeOutputResult {
            output_message: format!("TreeMerge failed to process items."),
        }
    }
}
